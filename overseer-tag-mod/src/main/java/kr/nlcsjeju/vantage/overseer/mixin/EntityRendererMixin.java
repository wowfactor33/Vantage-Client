package kr.nlcsjeju.vantage.overseer.mixin;

import kr.nlcsjeju.vantage.overseer.VantageOverseerClient;
import net.minecraft.client.font.TextRenderer;
import net.minecraft.client.render.VertexConsumerProvider;
import net.minecraft.client.render.entity.EntityRenderDispatcher;
import net.minecraft.client.render.entity.EntityRenderer;
import net.minecraft.client.util.math.MatrixStack;
import net.minecraft.entity.Entity;
import net.minecraft.entity.player.PlayerEntity;
import net.minecraft.text.MutableText;
import net.minecraft.text.OrderedText;
import net.minecraft.text.Style;
import net.minecraft.text.Text;
import net.minecraft.text.TextColor;
import org.joml.Matrix4f;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(EntityRenderer.class)
public abstract class EntityRendererMixin<T extends Entity> {
    private static final double CYCLE_SPEED = 1.45D;
    private static final double LETTER_SPACING = 0.23D;
    private static final int BACKGROUND_COLOR = 0x80000000;
    private static final double NAME_TAG_DISTANCE_SQ = 4096.0D;

    @Shadow
    @Final
    protected EntityRenderDispatcher dispatcher;

    @Shadow
    protected abstract TextRenderer getTextRenderer();

    @Inject(method = "render", at = @At("TAIL"))
    private void vantage$renderOverseerTag(
        T entity,
        float yaw,
        float tickDelta,
        MatrixStack matrices,
        VertexConsumerProvider vertexConsumers,
        int light,
        CallbackInfo ci
    ) {
        if (!(entity instanceof PlayerEntity player)) {
            return;
        }

        VantageOverseerClient.PlayerLabelProfile profile = VantageOverseerClient.getProfile(player.getUuid());
        if (profile == null) {
            return;
        }

        if (this.dispatcher.getSquaredDistanceToCamera(entity) > NAME_TAG_DISTANCE_SQ) {
            return;
        }

        OrderedText labelText = buildAnimatedText(profile, player.age + tickDelta);
        TextRenderer textRenderer = this.getTextRenderer();
        float textWidth = -textRenderer.getWidth(labelText) / 2.0F;
        boolean seeThrough = !player.isSneaky();

        matrices.push();
        matrices.translate(0.0D, player.getHeight() + profile.verticalOffset(), 0.0D);
        matrices.multiply(this.dispatcher.getRotation());
        matrices.scale(-0.025F, -0.025F, 0.025F);

        Matrix4f matrix4f = matrices.peek().getPositionMatrix();
        TextRenderer.TextLayerType layerType = seeThrough
            ? TextRenderer.TextLayerType.SEE_THROUGH
            : TextRenderer.TextLayerType.NORMAL;

        textRenderer.draw(
            labelText,
            textWidth,
            0.0F,
            0xFFFFFFFF,
            false,
            matrix4f,
            vertexConsumers,
            layerType,
            BACKGROUND_COLOR,
            light
        );

        if (seeThrough) {
            textRenderer.draw(
                labelText,
                textWidth,
                0.0F,
                0xFFFFFFFF,
                false,
                matrix4f,
                vertexConsumers,
                TextRenderer.TextLayerType.NORMAL,
                0,
                light
            );
        }

        matrices.pop();
    }

    private static OrderedText buildAnimatedText(VantageOverseerClient.PlayerLabelProfile profile, float age) {
        MutableText root = Text.empty();
        double time = age * 0.05D * CYCLE_SPEED;
        String label = profile.text();

        for (int index = 0; index < label.length(); index++) {
            double phase = time - (index * LETTER_SPACING);
            int color = gradientColor(profile.gradientStops(), phase);

            root.append(
                Text.literal(String.valueOf(label.charAt(index)))
                    .setStyle(
                        Style.EMPTY
                            .withBold(true)
                            .withColor(TextColor.fromRgb(color))
                    )
            );
        }

        return root.asOrderedText();
    }

    private static int gradientColor(int[] gradientStops, double phase) {
        double wrapped = phase % gradientStops.length;
        if (wrapped < 0.0D) {
            wrapped += gradientStops.length;
        }

        int startIndex = (int) Math.floor(wrapped);
        int endIndex = (startIndex + 1) % gradientStops.length;
        float progress = (float) (wrapped - startIndex);

        return mixRgb(gradientStops[startIndex], gradientStops[endIndex], progress);
    }

    private static int mixRgb(int start, int end, float progress) {
        int startRed = (start >> 16) & 0xFF;
        int startGreen = (start >> 8) & 0xFF;
        int startBlue = start & 0xFF;

        int endRed = (end >> 16) & 0xFF;
        int endGreen = (end >> 8) & 0xFF;
        int endBlue = end & 0xFF;

        int red = lerp(startRed, endRed, progress);
        int green = lerp(startGreen, endGreen, progress);
        int blue = lerp(startBlue, endBlue, progress);

        return (red << 16) | (green << 8) | blue;
    }

    private static int lerp(int start, int end, float progress) {
        return Math.round(start + ((end - start) * progress));
    }
}
