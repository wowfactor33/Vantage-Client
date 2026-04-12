package kr.nlcsjeju.vantage.overseer;

import java.util.Map;
import java.util.UUID;
import net.fabricmc.api.ClientModInitializer;

public final class VantageOverseerClient implements ClientModInitializer {
    public static final UUID OVERSEER_UUID =
        UUID.fromString("fb88a4ac-5adc-458f-8894-1e57eb2420c5");
    public static final String OVERSEER_TEXT = "« OVERSEER »";
    public static final String TESTER_WELCOME_TEXT = "Welcome! My pre-alpha testers!";
    public static final PlayerLabelProfile OVERSEER_PROFILE = new PlayerLabelProfile(
        OVERSEER_TEXT,
        new int[] {0x00008B, 0x00FFFF, 0xFFFFFF},
        0.85D
    );
    public static final PlayerLabelProfile TESTER_PROFILE = new PlayerLabelProfile(
        TESTER_WELCOME_TEXT,
        new int[] {0x1E3A8A, 0x22C55E, 0xE2E8F0},
        0.65D
    );
    private static final Map<UUID, PlayerLabelProfile> LABEL_PROFILES = Map.of(
        OVERSEER_UUID, OVERSEER_PROFILE,
        UUID.fromString("c5f2a463-76fb-40da-ba59-fde665a17ee7"), TESTER_PROFILE,
        UUID.fromString("f476a45d-f989-4b76-b3dc-714e1e280c56"), TESTER_PROFILE
    );

    @Override
    public void onInitializeClient() {
        // Client-only mixin mod. No bootstrap work needed yet.
    }

    public static PlayerLabelProfile getProfile(UUID uuid) {
        return LABEL_PROFILES.get(uuid);
    }

    public record PlayerLabelProfile(String text, int[] gradientStops, double verticalOffset) {
    }
}
