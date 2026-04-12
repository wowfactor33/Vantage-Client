import { createServer } from 'node:http';
import { readFileSync, existsSync, mkdirSync, writeFileSync } from 'node:fs';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';

loadEnvFile();

const PORT = Number(process.env.PORT || 8787);
const PUBLIC_BASE_URL = (process.env.PUBLIC_BASE_URL || `http://localhost:${PORT}`).replace(/\/$/, '');
const MICROSOFT_CLIENT_ID = process.env.MICROSOFT_CLIENT_ID || '';
const MICROSOFT_CLIENT_SECRET = process.env.MICROSOFT_CLIENT_SECRET || '';
const COMPLETE_REDIRECT_URL = (process.env.COMPLETE_REDIRECT_URL || 'https://auth.vantage.local/complete').replace(/\/$/, '');
const DATA_DIR_URL = new URL('./data/', import.meta.url);
const SESSIONS_PATH_URL = new URL('./data/sessions.json', import.meta.url);
const PERSISTENT_SESSION_STORAGE = /^(1|true|yes|on)$/i.test(process.env.PERSISTENT_SESSION_STORAGE || '');
const CONFIGURED = Boolean(MICROSOFT_CLIENT_ID && MICROSOFT_CLIENT_SECRET);

const AUTHORIZE_URL = 'https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize';
const TOKEN_URL = 'https://login.microsoftonline.com/consumers/oauth2/v2.0/token';
const SCOPE = 'xboxlive.signin xboxlive.offline_access';
const CALLBACK_PATH = '/auth/microsoft/callback';
const CALLBACK_URL = `${PUBLIC_BASE_URL}${CALLBACK_PATH}`;

const XBOX_LIVE_AUTH_URL = 'https://user.auth.xboxlive.com/user/authenticate';
const XSTS_AUTH_URL = 'https://xsts.auth.xboxlive.com/xsts/authorize';
const MINECRAFT_LOGIN_URL = 'https://api.minecraftservices.com/authentication/login_with_xbox';
const MINECRAFT_STORE_URL = 'https://api.minecraftservices.com/entitlements/mcstore';
const MINECRAFT_PROFILE_URL = 'https://api.minecraftservices.com/minecraft/profile';

const pendingAuth = new Map();
const pendingGrants = new Map();
const sessions = new Map();

loadPersistedSessions();

if (!MICROSOFT_CLIENT_SECRET) {
  console.warn('[vantage-auth] MICROSOFT_CLIENT_SECRET is empty. Microsoft login will fail until it is set.');
}

setInterval(cleanupMemory, 60_000).unref();

const server = createServer(async (req, res) => {
  try {
    const url = new URL(req.url || '/', PUBLIC_BASE_URL);

    if (req.method === 'GET' && url.pathname === '/health') {
      return json(res, 200, {
        ok: true,
        service: 'vantage-auth-service',
        configured: CONFIGURED,
        persistentSessionStorage: PERSISTENT_SESSION_STORAGE,
        sessionCount: sessions.size,
        callbackUrl: CALLBACK_URL,
        storagePath: PERSISTENT_SESSION_STORAGE ? fileURLToPath(SESSIONS_PATH_URL) : null,
        message: CONFIGURED
          ? 'Vantage auth service is ready.'
          : 'Vantage sign-in is temporarily unavailable on this build.',
      });
    }

    if (req.method === 'GET' && url.pathname === '/auth/microsoft/start') {
      const launcherState = (url.searchParams.get('launcher_state') || '').trim();
      if (!launcherState) {
        return json(res, 400, { error: 'launcher_state is required' });
      }
      if (!CONFIGURED) {
        return html(
          res,
          503,
          renderStatusPage({
            title: 'Microsoft Sign-In Unavailable',
            eyebrow: 'Authentication',
            accent: '#f59e0b',
            body: 'Microsoft sign-in is temporarily unavailable right now.',
            detail: 'Please close this window and try again in a moment.',
            actionLabel: 'Refresh',
            actionHref: `${PUBLIC_BASE_URL}/auth/microsoft/start?launcher_state=${encodeURIComponent(launcherState)}`,
          }),
        );
      }

      const state = randomToken(24);
      pendingAuth.set(state, {
        launcherState,
        createdAt: Date.now(),
      });

      const authUrl = new URL(AUTHORIZE_URL);
      authUrl.searchParams.set('client_id', MICROSOFT_CLIENT_ID);
      authUrl.searchParams.set('response_type', 'code');
      authUrl.searchParams.set('redirect_uri', CALLBACK_URL);
      authUrl.searchParams.set('scope', SCOPE);
      authUrl.searchParams.set('state', state);
      authUrl.searchParams.set('prompt', 'select_account');

      return html(
        res,
        200,
        renderStatusPage({
          title: 'Connecting to Microsoft',
          eyebrow: 'Vantage Account',
          accent: '#38bdf8',
          body: 'Vantage is opening the Microsoft sign-in screen.',
          detail: 'If nothing happens in a moment, use the button below.',
          actionLabel: 'Continue to Microsoft',
          actionHref: authUrl.toString(),
          autoRedirectUrl: authUrl.toString(),
        }),
      );
    }

    if (req.method === 'GET' && url.pathname === CALLBACK_PATH) {
      const state = url.searchParams.get('state') || '';
      const code = url.searchParams.get('code') || '';
      const error = url.searchParams.get('error') || '';

      const pending = pendingAuth.get(state);
      pendingAuth.delete(state);

      if (!pending) {
        return redirect(res, buildCompleteUrl({ error: 'Missing or expired login state' }));
      }

      if (error) {
        return redirect(res, buildCompleteUrl({
          state: pending.launcherState,
          error,
        }));
      }

      try {
        const tokenSet = await redeemAuthorizationCode(code);
        const session = await buildMinecraftSession(tokenSet);
        const sessionId = randomToken(24);
        const grantToken = randomToken(24);

        sessions.set(sessionId, {
          ...session,
          createdAt: Date.now(),
          updatedAt: Date.now(),
        });
        persistSessions();
        pendingGrants.set(grantToken, {
          sessionId,
          launcherState: pending.launcherState,
          createdAt: Date.now(),
        });

        return redirect(res, buildCompleteUrl({
          state: pending.launcherState,
          grant: grantToken,
        }));
      } catch (authError) {
        return redirect(res, buildCompleteUrl({
          state: pending.launcherState,
          error: authError.message || 'Authentication failed',
        }));
      }
    }

    if (req.method === 'POST' && url.pathname === '/api/launcher/exchange') {
      const body = await readJson(req);
      const grantToken = (body.grantToken || '').trim();
      const launcherState = (body.launcherState || '').trim();
      const pending = pendingGrants.get(grantToken);
      pendingGrants.delete(grantToken);

      if (!pending) {
        return json(res, 400, { error: 'invalid_grant_token' });
      }

      if (launcherState && launcherState !== pending.launcherState) {
        return json(res, 400, { error: 'invalid_launcher_state' });
      }

      const session = sessions.get(pending.sessionId);
      if (!session) {
        return json(res, 400, { error: 'missing_session' });
      }

      return json(res, 200, serializeSession(pending.sessionId, session));
    }

    if (req.method === 'POST' && url.pathname === '/api/launcher/refresh') {
      const body = await readJson(req);
      const sessionId = (body.sessionId || '').trim();
      const directRefreshToken = (body.refreshToken || '').trim();
      const session = sessionId ? sessions.get(sessionId) : null;
      const refreshToken = directRefreshToken || session?.microsoftRefreshToken || '';

      if (!refreshToken) {
        return json(res, 400, { error: 'session_not_refreshable' });
      }

      const refreshedTokens = await refreshMicrosoftToken(refreshToken);
      const refreshedSession = await buildMinecraftSession(refreshedTokens, session);

      if (sessionId && session) {
        sessions.set(sessionId, {
          ...refreshedSession,
          createdAt: session.createdAt,
          updatedAt: Date.now(),
        });
        persistSessions();
        return json(res, 200, serializeSession(sessionId, sessions.get(sessionId)));
      }

      return json(res, 200, serializeSession('', {
        ...refreshedSession,
        createdAt: Date.now(),
        updatedAt: Date.now(),
      }));
    }

    if (req.method === 'POST' && url.pathname === '/api/launcher/logout') {
      const body = await readJson(req);
      const sessionId = (body.sessionId || '').trim();
      sessions.delete(sessionId);
      persistSessions();
      return json(res, 200, { ok: true });
    }

    json(res, 404, { error: 'not_found' });
  } catch (error) {
    console.error('[vantage-auth] request failed', error);
    json(res, 500, {
      error: 'internal_error',
      message: error.message || 'Unexpected server error',
    });
  }
});

server.listen(PORT, () => {
  console.log(`[vantage-auth] listening on ${PUBLIC_BASE_URL}`);
});

function loadEnvFile() {
  const envPath = new URL('./.env', import.meta.url);
  if (!existsSync(envPath)) {
    return;
  }

  const source = readFileSync(envPath, 'utf8');
  for (const line of source.split(/\r?\n/)) {
    if (!line || line.trim().startsWith('#')) continue;
    const separatorIndex = line.indexOf('=');
    if (separatorIndex === -1) continue;
    const key = line.slice(0, separatorIndex).trim();
    const value = line.slice(separatorIndex + 1).trim();
    if (key && !(key in process.env)) {
      process.env[key] = value;
    }
  }
}

function loadPersistedSessions() {
  if (!PERSISTENT_SESSION_STORAGE) {
    return;
  }

  mkdirSync(DATA_DIR_URL, { recursive: true });
  if (!existsSync(SESSIONS_PATH_URL)) {
    return;
  }

  try {
    const parsed = JSON.parse(readFileSync(SESSIONS_PATH_URL, 'utf8'));
    for (const [sessionId, session] of Object.entries(parsed.sessions || {})) {
      sessions.set(sessionId, session);
    }
  } catch (error) {
    console.warn('[vantage-auth] Failed to load persisted sessions:', error.message || error);
  }
}

function persistSessions() {
  if (!PERSISTENT_SESSION_STORAGE) {
    return;
  }

  mkdirSync(DATA_DIR_URL, { recursive: true });
  const payload = {
    version: 1,
    updatedAt: new Date().toISOString(),
    sessions: Object.fromEntries(sessions.entries()),
  };

  writeFileSync(SESSIONS_PATH_URL, `${JSON.stringify(payload, null, 2)}\n`, {
    mode: 0o600,
  });
}

function randomToken(bytes = 32) {
  return crypto.randomBytes(bytes).toString('hex');
}

function cleanupMemory() {
  const now = Date.now();
  let sessionsChanged = false;
  for (const [key, value] of pendingAuth.entries()) {
    if (now - value.createdAt > 10 * 60_000) {
      pendingAuth.delete(key);
    }
  }

  for (const [key, value] of pendingGrants.entries()) {
    if (now - value.createdAt > 5 * 60_000) {
      pendingGrants.delete(key);
    }
  }

  for (const [key, value] of sessions.entries()) {
    if (now - value.updatedAt > 30 * 24 * 60 * 60_000) {
      sessions.delete(key);
      sessionsChanged = true;
    }
  }

  if (sessionsChanged) {
    persistSessions();
  }
}

async function redeemAuthorizationCode(code) {
  const response = await fetch(TOKEN_URL, {
    method: 'POST',
    headers: {
      'content-type': 'application/x-www-form-urlencoded',
    },
    body: new URLSearchParams({
      client_id: MICROSOFT_CLIENT_ID,
      client_secret: MICROSOFT_CLIENT_SECRET,
      code,
      redirect_uri: CALLBACK_URL,
      grant_type: 'authorization_code',
      scope: SCOPE,
    }),
  });

  return readMicrosoftTokenResponse(response, 'Microsoft authorization code');
}

async function refreshMicrosoftToken(refreshToken) {
  const response = await fetch(TOKEN_URL, {
    method: 'POST',
    headers: {
      'content-type': 'application/x-www-form-urlencoded',
    },
    body: new URLSearchParams({
      client_id: MICROSOFT_CLIENT_ID,
      client_secret: MICROSOFT_CLIENT_SECRET,
      refresh_token: refreshToken,
      grant_type: 'refresh_token',
      scope: SCOPE,
    }),
  });

  return readMicrosoftTokenResponse(response, 'Microsoft refresh token');
}

async function buildMinecraftSession(tokenSet, previousSession = null) {
  const xbl = await postJson(XBOX_LIVE_AUTH_URL, {
    Properties: {
      AuthMethod: 'RPS',
      SiteName: 'user.auth.xboxlive.com',
      RpsTicket: `d=${tokenSet.access_token}`,
    },
    RelyingParty: 'http://auth.xboxlive.com',
    TokenType: 'JWT',
  }, {
    'x-xbl-contract-version': '1',
  }, 'Xbox Live authentication');

  const xsts = await postJson(XSTS_AUTH_URL, {
    Properties: {
      SandboxId: 'RETAIL',
      UserTokens: [xbl.Token],
    },
    RelyingParty: 'rp://api.minecraftservices.com/',
    TokenType: 'JWT',
  }, {
    'x-xbl-contract-version': '1',
  }, 'Xbox XSTS authentication');

  const userHash = xsts?.DisplayClaims?.xui?.[0]?.uhs;
  if (!userHash) {
    throw new Error('Xbox XSTS did not return a valid user hash.');
  }

  const minecraft = await postJson(MINECRAFT_LOGIN_URL, {
    identityToken: `XBL3.0 x=${userHash};${xsts.Token}`,
  }, {}, 'Minecraft authentication');

  const entitlementResponse = await fetch(MINECRAFT_STORE_URL, {
    headers: {
      authorization: `Bearer ${minecraft.access_token}`,
    },
  });
  const entitlements = await entitlementResponse.json();
  if (!entitlementResponse.ok) {
    throw new Error(`Minecraft ownership check failed: ${JSON.stringify(entitlements)}`);
  }
  if (!Array.isArray(entitlements.items) || entitlements.items.length === 0) {
    throw new Error('This Microsoft account does not appear to own Minecraft: Java Edition.');
  }

  const profileResponse = await fetch(MINECRAFT_PROFILE_URL, {
    headers: {
      authorization: `Bearer ${minecraft.access_token}`,
    },
  });
  const profile = await profileResponse.json();
  if (!profileResponse.ok) {
    throw new Error(`Minecraft profile lookup failed: ${JSON.stringify(profile)}`);
  }

  return {
    username: profile.name,
    uuid: hyphenateUuid(profile.id),
    minecraftAccessToken: minecraft.access_token,
    microsoftRefreshToken: tokenSet.refresh_token || previousSession?.microsoftRefreshToken || null,
    verifiedAt: previousSession?.verifiedAt || new Date().toISOString(),
  };
}

async function postJson(url, body, extraHeaders = {}, label = 'request') {
  const response = await fetch(url, {
    method: 'POST',
    headers: {
      'content-type': 'application/json',
      ...extraHeaders,
    },
    body: JSON.stringify(body),
  });

  const data = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(`${label} failed (${response.status}): ${JSON.stringify(data)}`);
  }
  return data;
}

async function readMicrosoftTokenResponse(response, label) {
  const body = await response.text();
  let parsed = {};

  try {
    parsed = JSON.parse(body);
  } catch {
    parsed = Object.fromEntries(new URLSearchParams(body));
  }

  if (!response.ok) {
    throw new Error(parsed.error_description || `${label} failed (${response.status})`);
  }

  if (!parsed.access_token) {
    throw new Error(`${label} did not return an access token.`);
  }

  return parsed;
}

function serializeSession(sessionId, session) {
  return {
    sessionId,
    username: session.username,
    uuid: session.uuid,
    accessToken: session.minecraftAccessToken,
    refreshToken: session.microsoftRefreshToken,
    verifiedAt: session.verifiedAt,
  };
}

function buildCompleteUrl({ grant = '', state = '', error = '' }) {
  const url = new URL(COMPLETE_REDIRECT_URL);
  if (grant) {
    url.searchParams.set('grant', grant);
  }
  if (state) {
    url.searchParams.set('state', state);
  }
  if (error) {
    url.searchParams.set('error', error);
  }
  return url.toString();
}

function hyphenateUuid(raw) {
  if (!raw || raw.includes('-') || raw.length !== 32) {
    return raw;
  }

  return `${raw.slice(0, 8)}-${raw.slice(8, 12)}-${raw.slice(12, 16)}-${raw.slice(16, 20)}-${raw.slice(20)}`;
}

function renderStatusPage({
  title,
  eyebrow,
  body,
  detail,
  actionLabel,
  actionHref,
  autoRedirectUrl = '',
  accent = '#38bdf8',
}) {
  const safeTitle = escapeHtml(title);
  const safeEyebrow = escapeHtml(eyebrow);
  const safeBody = escapeHtml(body);
  const safeDetail = escapeHtml(detail);
  const safeLabel = escapeHtml(actionLabel);
  const safeHref = escapeHtml(actionHref);
  const safeAccent = escapeHtml(accent);
  const escapedRedirect = JSON.stringify(autoRedirectUrl || '');

  return `<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>${safeTitle}</title>
    <style>
      :root {
        color-scheme: dark;
      }
      body {
        margin: 0;
        min-height: 100vh;
        display: grid;
        place-items: center;
        background:
          radial-gradient(circle at top, rgba(56, 189, 248, 0.14), transparent 34%),
          linear-gradient(180deg, #020617, #0f172a);
        color: #e2e8f0;
        font-family: Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, sans-serif;
      }
      .shell {
        width: min(460px, calc(100vw - 40px));
        padding: 28px;
        border-radius: 28px;
        background: rgba(15, 23, 42, 0.92);
        border: 1px solid rgba(148, 163, 184, 0.18);
        box-shadow: 0 24px 60px rgba(2, 6, 23, 0.45);
      }
      .eyebrow {
        margin-bottom: 12px;
        font-size: 12px;
        letter-spacing: 0.18em;
        text-transform: uppercase;
        color: ${safeAccent};
        font-weight: 700;
      }
      h1 {
        margin: 0 0 12px;
        font-size: 32px;
        line-height: 1.05;
      }
      p {
        margin: 0;
        line-height: 1.6;
        color: #cbd5e1;
      }
      .detail {
        margin-top: 12px;
        color: #94a3b8;
        font-size: 14px;
      }
      .actions {
        margin-top: 22px;
      }
      a {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        min-height: 44px;
        padding: 0 16px;
        border-radius: 14px;
        background: ${safeAccent};
        color: #020617;
        text-decoration: none;
        font-weight: 700;
      }
    </style>
  </head>
  <body>
    <main class="shell">
      <div class="eyebrow">${safeEyebrow}</div>
      <h1>${safeTitle}</h1>
      <p>${safeBody}</p>
      <p class="detail">${safeDetail}</p>
      <div class="actions">
        <a href="${safeHref}">${safeLabel}</a>
      </div>
    </main>
    <script>
      const redirectUrl = ${escapedRedirect};
      if (redirectUrl) {
        setTimeout(() => window.location.replace(redirectUrl), 180);
      }
    </script>
  </body>
</html>`;
}

function escapeHtml(value) {
  return String(value)
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#39;');
}

async function readJson(req) {
  const chunks = [];
  for await (const chunk of req) {
    chunks.push(chunk);
  }
  if (!chunks.length) {
    return {};
  }
  return JSON.parse(Buffer.concat(chunks).toString('utf8'));
}

function redirect(res, location) {
  res.writeHead(302, { location });
  res.end();
}

function html(res, status, body) {
  res.writeHead(status, {
    'content-type': 'text/html; charset=utf-8',
    'content-length': Buffer.byteLength(body),
  });
  res.end(body);
}

function json(res, status, body) {
  const payload = JSON.stringify(body);
  res.writeHead(status, {
    'content-type': 'application/json; charset=utf-8',
    'content-length': Buffer.byteLength(payload),
  });
  res.end(payload);
}
