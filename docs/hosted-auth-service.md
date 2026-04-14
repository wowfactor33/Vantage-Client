# Hosted Microsoft Auth Service

Vantage now works best with a hosted Microsoft auth helper instead of a local `localhost:8787` service. This keeps the `.dmg` build simple for testers, because the launcher can open Microsoft sign-in without asking them to run Node in the background.

## Cheapest setup

The easiest free option right now is [Render](https://render.com/). Their free web services can sleep when idle, so the first sign-in after a long pause may take a few extra seconds, but it is still a good fit for pre-alpha testing.

## Deploy on Render

1. Push this repo to GitHub.
2. In Render, create a new **Blueprint** or **Web Service** from the repo.
3. Point the service root to `services/vantage-auth-service`.
4. Use:

```bash
Build command: npm install
Start command: npm start
```

5. Set these Render environment variables:

```bash
PUBLIC_BASE_URL=https://your-service-name.onrender.com
MICROSOFT_CLIENT_ID=your-entra-app-client-id
MICROSOFT_CLIENT_SECRET=your-entra-app-client-secret
COMPLETE_REDIRECT_URL=https://auth.vantage.local/complete
PERSISTENT_SESSION_STORAGE=true
```

6. In Microsoft Entra, add this exact redirect URI to your app registration:

```text
https://your-service-name.onrender.com/auth/microsoft/callback
```

## Point Vantage at the hosted service

Set this in [`src-tauri/.env`](/Users/wesley/Downloads/files/src-tauri/.env.example):

```bash
VANTAGE_AUTH_SERVICE_URL=https://your-service-name.onrender.com
VANTAGE_AUTH_SERVICE_COMPLETE_URL=https://auth.vantage.local/complete
```

Then rebuild the app so Rust bakes that hosted URL into the packaged launcher.

## Notes

- `https://auth.vantage.local/complete` is only used as the intercepted hand-off inside the embedded sign-in window. It does not need to be a real public site.
- The hosted service must stay online for Microsoft login and token refresh to work.
- If Render is sleeping, the first login attempt can feel slow. A second click usually succeeds once the service wakes up.
