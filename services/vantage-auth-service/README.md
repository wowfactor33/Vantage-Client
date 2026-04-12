# Vantage Auth Service

Small Node auth service for Vantage Microsoft/Xbox/Minecraft login.

## Setup

1. Copy `.env.example` to `.env`
2. Fill in `MICROSOFT_CLIENT_SECRET`
3. Run:

```bash
node server.mjs
```

The launcher expects the service at `http://localhost:8787` by default.

## What it does

- starts Microsoft login
- redeems the auth code with the app secret
- exchanges Microsoft -> Xbox Live -> XSTS -> Minecraft
- verifies Minecraft ownership
- returns a short-lived launcher grant to Vantage
- supports token refresh for the launcher
- keeps sessions in memory by default
- can optionally persist sessions to `services/vantage-auth-service/data/sessions.json` when `PERSISTENT_SESSION_STORAGE=true`
- exposes `GET /health` so the launcher can verify the service before opening the sign-in window

## Notes

- Persistent session storage is disabled by default for privacy-sensitive local builds.
- If Microsoft sign-in does not open, check `/health` first or confirm `MICROSOFT_CLIENT_SECRET` is set in `.env`.
