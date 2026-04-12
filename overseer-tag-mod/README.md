# Vantage Overseer Tag

Small Fabric client mod for Minecraft `1.20.1` that renders a custom animated Overseer tag over a single developer UUID:

- UUID: `fb88a4ac-5adc-458f-8894-1e57eb2420c5`
- Tag: `« OVERSEER »`

## Build

Run:

```bash
./gradlew build
```

The built jar will be in `build/libs/`.

## LiquidBounce Compatibility

The render hook is injected at the tail of `EntityRenderer.render`, not by replacing vanilla nametag text. That keeps it out of the way of most nametag mods and usually makes it appear above the normal name instead of fighting it.

If a LiquidBounce build fully suppresses entity label rendering with a deeper custom renderer, you may still want a dedicated LiquidBounce-side integration later.
