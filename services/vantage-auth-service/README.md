# Vantage Auth Service

Small Node auth service for Vantage Microsoft/Xbox/Minecraft login.

This service is now meant to run as a hosted helper for packaged Vantage builds. Local `localhost:8787` development is still possible, but production and tester builds should point at a hosted URL instead.

## What it does

- starts Microsoft login
- redeems the auth code with the app secret
- exchanges Microsoft -> Xbox Live -> XSTS -> Minecraft
- verifies Minecraft ownership
- returns a short-lived launcher grant to Vantage
- supports token refresh for the launcher
- can persist sessions to `services/vantage-auth-service/data/sessions.json` when `PERSISTENT_SESSION_STORAGE=true`
- exposes `GET /health` so the launcher can verify the service before opening the sign-in window

## Local development

1. Copy `.env.example` to `.env`
2. Fill in `MICROSOFT_CLIENT_ID`, `MICROSOFT_CLIENT_SECRET`, and `PUBLIC_BASE_URL`
3. Run:

```bash
npm install
npm start
```

If you want the launcher to use the local service during development, point `VANTAGE_AUTH_SERVICE_URL` to `http://localhost:8787`.

## Hosted deployment

See [`docs/hosted-auth-service.md`](/Users/wesley/Downloads/files/docs/hosted-auth-service.md) for the recommended free Render flow.

## Notes

- `COMPLETE_REDIRECT_URL` should stay aligned with the launcher build. The default `https://auth.vantage.local/complete` is fine for the embedded Vantage sign-in window.
- If Microsoft sign-in does not open, check `/health` first and confirm your hosted service has valid `MICROSOFT_CLIENT_ID` / `MICROSOFT_CLIENT_SECRET` values.
