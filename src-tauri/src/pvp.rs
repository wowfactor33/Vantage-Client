// pvp.rs — Vantage Client PvP Profile System

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum PvpMode {
    Legacy,
    #[default]
    Modern,
}

impl PvpMode {
    pub fn display_name(&self) -> &str {
        match self {
            PvpMode::Legacy => "Legacy PvP (1.7 / 1.8)",
            PvpMode::Modern => "Modern PvP (1.9+)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyPvpConfig {
    pub disable_attack_cooldown: bool,
    pub enable_sword_blocking: bool,
    pub legacy_knockback: bool,
    pub attack_reach: f32,
    pub attack_cooldown_ticks: u32,
    pub sprint_reset_on_hit: bool,
    pub legacy_bow: bool,
    pub disable_sweep: bool,
}

impl Default for LegacyPvpConfig {
    fn default() -> Self {
        Self {
            disable_attack_cooldown: true,
            enable_sword_blocking: true,
            legacy_knockback: true,
            attack_reach: 3.0,
            attack_cooldown_ticks: 0,
            sprint_reset_on_hit: true,
            legacy_bow: true,
            disable_sweep: true,
        }
    }
}

impl LegacyPvpConfig {
    pub fn to_jvm_args(&self) -> Vec<String> {
        vec![
            "-Dvantage.pvp.mode=legacy".into(),
            format!("-Dvantage.pvp.disableCooldown={}", self.disable_attack_cooldown),
            format!("-Dvantage.pvp.swordBlocking={}", self.enable_sword_blocking),
            format!("-Dvantage.pvp.legacyKnockback={}", self.legacy_knockback),
            format!("-Dvantage.pvp.attackReach={}", self.attack_reach),
            format!("-Dvantage.pvp.cooldownTicks={}", self.attack_cooldown_ticks),
            format!("-Dvantage.pvp.sprintReset={}", self.sprint_reset_on_hit),
            format!("-Dvantage.pvp.legacyBow={}", self.legacy_bow),
            format!("-Dvantage.pvp.disableSweep={}", self.disable_sweep),
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModernPvpConfig {
    pub show_cooldown_indicator: bool,
    pub enable_shields: bool,
    pub enable_sweep: bool,
    pub axe_disable_shield: bool,
    pub axe_stun_duration_ticks: u32,
    pub attack_reach: f32,
    pub sword_cooldown_ticks: u32,
    pub axe_cooldown_ticks: u32,
    pub crit_angle_threshold: f32,
}

impl Default for ModernPvpConfig {
    fn default() -> Self {
        Self {
            show_cooldown_indicator: true,
            enable_shields: true,
            enable_sweep: true,
            axe_disable_shield: true,
            axe_stun_duration_ticks: 100,
            attack_reach: 3.0,
            sword_cooldown_ticks: 4,
            axe_cooldown_ticks: 10,
            crit_angle_threshold: 10.0,
        }
    }
}

impl ModernPvpConfig {
    pub fn to_jvm_args(&self) -> Vec<String> {
        vec![
            "-Dvantage.pvp.mode=modern".into(),
            format!("-Dvantage.pvp.cooldownIndicator={}", self.show_cooldown_indicator),
            format!("-Dvantage.pvp.shields={}", self.enable_shields),
            format!("-Dvantage.pvp.sweep={}", self.enable_sweep),
            format!("-Dvantage.pvp.axeDisableShield={}", self.axe_disable_shield),
            format!("-Dvantage.pvp.axeStunTicks={}", self.axe_stun_duration_ticks),
            format!("-Dvantage.pvp.attackReach={}", self.attack_reach),
            format!("-Dvantage.pvp.swordCooldown={}", self.sword_cooldown_ticks),
            format!("-Dvantage.pvp.axeCooldown={}", self.axe_cooldown_ticks),
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PvpProfile {
    pub mode: PvpMode,
    pub legacy: LegacyPvpConfig,
    pub modern: ModernPvpConfig,
}

impl PvpProfile {
    pub fn set_mode(&mut self, mode: PvpMode) {
        self.mode = mode;
    }

    pub fn active_jvm_args(&self) -> Vec<String> {
        match &self.mode {
            PvpMode::Legacy => self.legacy.to_jvm_args(),
            PvpMode::Modern => self.modern.to_jvm_args(),
        }
    }
}