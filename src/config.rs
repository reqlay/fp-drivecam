use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DriveCamConfig {
    pub enabled: bool,
    pub drift_look_strength: f32,
    pub steer_look_deg_per_rads: f32,
    pub max_yaw_deg: f32,
    pub min_speed_mps: f32,
    pub full_speed_mps: f32,
    pub brake_accel_pitch_deg_per_g: f32,
    pub brake_accel_shift_m_per_g: f32,
    pub lateral_roll_deg_per_g: f32,
    pub lateral_shift_m_per_g: f32,
    pub terrain_pitch_scale: f32,
    pub bump_shift_m_per_g: f32,
    pub impact_pitch_deg: f32,
    pub impact_front_shift_m: f32,
    pub impact_rear_shift_m: f32,
    pub impact_side_shift_m: f32,
    pub impact_side_roll_deg: f32,
    pub impact_rebound: f32,
    pub max_pitch_deg: f32,
    pub max_roll_deg: f32,
    pub max_pos_offset_m: f32,
    pub yaw_attack_secs: f32,
    pub yaw_release_secs: f32,
    pub gforce_smooth_secs: f32,
    pub freelook_fade_start_deg: f32,
    pub freelook_fade_end_deg: f32,
    pub bike_wheelie_level: f32,
    pub bike_stoppie_level: f32,
    pub bike_horizon_deadzone_deg: f32,
    pub bike_horizon_max_deg: f32,
    pub bike_roll_level: f32,
    pub bike_roll_max_deg: f32,
    pub bike_lean_shift_m: f32,
    pub bike_lean_drop_m: f32,
    pub bike_wheelie_peek_m: f32,
    pub bike_wheelie_peek_roll_deg: f32,
    pub quad_lean_shift_m: f32,
    pub quad_lean_drop_m: f32,
    pub quad_lean_roll_deg: f32,
    pub debug_log: bool,
    pub trace_csv: bool,
}

impl Default for DriveCamConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            drift_look_strength: 0.72,
            steer_look_deg_per_rads: 12.0,
            max_yaw_deg: 28.0,
            min_speed_mps: 3.0,
            full_speed_mps: 11.0,
            brake_accel_pitch_deg_per_g: 1.5,
            brake_accel_shift_m_per_g: 0.018,
            lateral_roll_deg_per_g: 0.8,
            lateral_shift_m_per_g: 0.020,
            terrain_pitch_scale: 0.16,
            bump_shift_m_per_g: 0.010,
            impact_pitch_deg: 3.5,
            impact_front_shift_m: 0.060,
            impact_rear_shift_m: 0.030,
            impact_side_shift_m: 0.045,
            impact_side_roll_deg: 4.0,
            impact_rebound: 0.35,
            max_pitch_deg: 5.5,
            max_roll_deg: 5.5,
            max_pos_offset_m: 0.040,
            yaw_attack_secs: 0.12,
            yaw_release_secs: 0.35,
            gforce_smooth_secs: 0.18,
            freelook_fade_start_deg: 10.0,
            freelook_fade_end_deg: 35.0,
            bike_wheelie_level: 0.72,
            bike_stoppie_level: 0.35,
            bike_horizon_deadzone_deg: 6.0,
            bike_horizon_max_deg: 32.0,
            bike_roll_level: 0.55,
            bike_roll_max_deg: 22.0,
            bike_lean_shift_m: 0.055,
            bike_lean_drop_m: 0.020,
            bike_wheelie_peek_m: 0.250,
            bike_wheelie_peek_roll_deg: 6.0,
            quad_lean_shift_m: 0.065,
            quad_lean_drop_m: 0.020,
            quad_lean_roll_deg: 4.5,
            debug_log: false,
            trace_csv: false,
        }
    }
}

impl DriveCamConfig {
    pub fn parse(text: &str) -> Self {
        let mut cfg = Self::default();
        for raw in text.lines() {
            let line = raw.split(['#', ';']).next().unwrap_or("").trim();
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            let parse_bool = || match val.to_ascii_lowercase().as_str() {
                "1" | "true" | "on" | "yes" => Some(true),
                "0" | "false" | "off" | "no" => Some(false),
                _ => None,
            };
            let parse_f32 = |lo: f32, hi: f32| {
                val.parse::<f32>().ok().filter(|n| n.is_finite()).map(|n| n.clamp(lo, hi))
            };
            match key {
                "enabled" => if let Some(b) = parse_bool() { cfg.enabled = b; },
                "drift_look_strength" => if let Some(n) = parse_f32(0.0, 1.2) { cfg.drift_look_strength = n; },
                "steer_look_deg_per_rads" => if let Some(n) = parse_f32(0.0, 40.0) { cfg.steer_look_deg_per_rads = n; },
                "max_yaw_deg" => if let Some(n) = parse_f32(0.0, 60.0) { cfg.max_yaw_deg = n; },
                "min_speed_mps" => if let Some(n) = parse_f32(0.5, 20.0) { cfg.min_speed_mps = n; },
                "full_speed_mps" => if let Some(n) = parse_f32(1.0, 40.0) { cfg.full_speed_mps = n; },
                "brake_accel_pitch_deg_per_g" => if let Some(n) = parse_f32(0.0, 10.0) { cfg.brake_accel_pitch_deg_per_g = n; },
                "brake_accel_shift_m_per_g" => if let Some(n) = parse_f32(0.0, 0.08) { cfg.brake_accel_shift_m_per_g = n; },
                "lateral_roll_deg_per_g" => if let Some(n) = parse_f32(-10.0, 10.0) { cfg.lateral_roll_deg_per_g = n; },
                "lateral_shift_m_per_g" => if let Some(n) = parse_f32(0.0, 0.08) { cfg.lateral_shift_m_per_g = n; },
                "terrain_pitch_scale" => if let Some(n) = parse_f32(-0.5, 0.5) { cfg.terrain_pitch_scale = n; },
                "bump_shift_m_per_g" => if let Some(n) = parse_f32(0.0, 0.05) { cfg.bump_shift_m_per_g = n; },
                "impact_pitch_deg" => if let Some(n) = parse_f32(0.0, 15.0) { cfg.impact_pitch_deg = n; },
                "impact_front_shift_m" => if let Some(n) = parse_f32(0.0, 0.12) { cfg.impact_front_shift_m = n; },
                "impact_rear_shift_m" => if let Some(n) = parse_f32(0.0, 0.08) { cfg.impact_rear_shift_m = n; },
                "impact_side_shift_m" => if let Some(n) = parse_f32(0.0, 0.10) { cfg.impact_side_shift_m = n; },
                "impact_side_roll_deg" => if let Some(n) = parse_f32(0.0, 15.0) { cfg.impact_side_roll_deg = n; },
                "impact_rebound" => if let Some(n) = parse_f32(0.0, 1.0) { cfg.impact_rebound = n; },
                "max_pitch_deg" => if let Some(n) = parse_f32(0.0, 20.0) { cfg.max_pitch_deg = n; },
                "max_roll_deg" => if let Some(n) = parse_f32(0.0, 20.0) { cfg.max_roll_deg = n; },
                "max_pos_offset_m" => if let Some(n) = parse_f32(0.0, 0.08) { cfg.max_pos_offset_m = n; },
                "yaw_attack_secs" => if let Some(n) = parse_f32(0.03, 0.6) { cfg.yaw_attack_secs = n; },
                "yaw_release_secs" => if let Some(n) = parse_f32(0.05, 1.2) { cfg.yaw_release_secs = n; },
                "yaw_smooth_secs" => if let Some(n) = parse_f32(0.03, 0.6) { cfg.yaw_attack_secs = n; },
                "gforce_smooth_secs" => if let Some(n) = parse_f32(0.04, 0.6) { cfg.gforce_smooth_secs = n; },
                "freelook_fade_start_deg" => if let Some(n) = parse_f32(2.0, 60.0) { cfg.freelook_fade_start_deg = n; },
                "freelook_fade_end_deg" => if let Some(n) = parse_f32(5.0, 90.0) { cfg.freelook_fade_end_deg = n; },
                "bike_horizon_level" => if let Some(n) = parse_f32(0.0, 1.0) {
                    cfg.bike_wheelie_level = n;
                    cfg.bike_stoppie_level = n;
                },
                "bike_wheelie_level" => if let Some(n) = parse_f32(0.0, 1.0) { cfg.bike_wheelie_level = n; },
                "bike_stoppie_level" => if let Some(n) = parse_f32(0.0, 1.0) { cfg.bike_stoppie_level = n; },
                "bike_horizon_deadzone_deg" => if let Some(n) = parse_f32(0.0, 20.0) { cfg.bike_horizon_deadzone_deg = n; },
                "bike_horizon_max_deg" => if let Some(n) = parse_f32(0.0, 45.0) { cfg.bike_horizon_max_deg = n; },
                "bike_roll_level" => if let Some(n) = parse_f32(0.0, 1.0) { cfg.bike_roll_level = n; },
                "bike_roll_max_deg" => if let Some(n) = parse_f32(0.0, 45.0) { cfg.bike_roll_max_deg = n; },
                "bike_lean_shift_m" => if let Some(n) = parse_f32(0.0, 0.15) { cfg.bike_lean_shift_m = n; },
                "bike_lean_drop_m" => if let Some(n) = parse_f32(0.0, 0.08) { cfg.bike_lean_drop_m = n; },
                "bike_wheelie_peek_m" => if let Some(n) = parse_f32(0.0, 0.45) { cfg.bike_wheelie_peek_m = n; },
                "bike_wheelie_peek_roll_deg" => if let Some(n) = parse_f32(0.0, 20.0) { cfg.bike_wheelie_peek_roll_deg = n; },
                "quad_lean_shift_m" => if let Some(n) = parse_f32(0.0, 0.15) { cfg.quad_lean_shift_m = n; },
                "quad_lean_drop_m" => if let Some(n) = parse_f32(0.0, 0.08) { cfg.quad_lean_drop_m = n; },
                "quad_lean_roll_deg" => if let Some(n) = parse_f32(0.0, 15.0) { cfg.quad_lean_roll_deg = n; },
                "debug_log" => if let Some(b) = parse_bool() { cfg.debug_log = b; },
                "trace_csv" => if let Some(b) = parse_bool() { cfg.trace_csv = b; },
                _ => {}
            }
        }
        if cfg.full_speed_mps <= cfg.min_speed_mps {
            cfg.full_speed_mps = cfg.min_speed_mps + 1.0;
        }
        if cfg.freelook_fade_end_deg <= cfg.freelook_fade_start_deg {
            cfg.freelook_fade_end_deg = cfg.freelook_fade_start_deg + 5.0;
        }
        cfg
    }

    pub fn default_ini() -> &'static str {
        concat!(
            "# fp-drivecam configuration (edits reload live in-game within 0.5 s)\n",
            "enabled = true\n",
            "\n",
            "# Look-ahead and drift tracking\n",
            "drift_look_strength = 0.72\n",
            "steer_look_deg_per_rads = 12.0\n",
            "max_yaw_deg = 28.0\n",
            "min_speed_mps = 3.0\n",
            "full_speed_mps = 11.0\n",
            "\n",
            "# G-force pitch, roll, head shift, terrain, bumps, and impacts\n",
            "brake_accel_pitch_deg_per_g = 1.5\n",
            "brake_accel_shift_m_per_g = 0.018\n",
            "lateral_roll_deg_per_g = 0.8\n",
            "lateral_shift_m_per_g = 0.020\n",
            "terrain_pitch_scale = 0.16\n",
            "bump_shift_m_per_g = 0.010\n",
            "impact_pitch_deg = 3.5\n",
            "impact_front_shift_m = 0.060\n",
            "impact_rear_shift_m = 0.030\n",
            "impact_side_shift_m = 0.045\n",
            "impact_side_roll_deg = 4.0\n",
            "impact_rebound = 0.35\n",
            "\n",
            "# Safety clamps and spring response\n",
            "max_pitch_deg = 5.5\n",
            "max_roll_deg = 5.5\n",
            "max_pos_offset_m = 0.040\n",
            "yaw_attack_secs = 0.12\n",
            "yaw_release_secs = 0.35\n",
            "gforce_smooth_secs = 0.18\n",
            "freelook_fade_start_deg = 10.0\n",
            "freelook_fade_end_deg = 35.0\n",
            "\n",
            "# Bike and quad horizon leveling, cornering lean, and wheelie peek\n",
            "bike_wheelie_level = 0.72\n",
            "bike_stoppie_level = 0.35\n",
            "bike_horizon_deadzone_deg = 6.0\n",
            "bike_horizon_max_deg = 32.0\n",
            "bike_roll_level = 0.55\n",
            "bike_roll_max_deg = 22.0\n",
            "bike_lean_shift_m = 0.055\n",
            "bike_lean_drop_m = 0.020\n",
            "bike_wheelie_peek_m = 0.250\n",
            "bike_wheelie_peek_roll_deg = 6.0\n",
            "quad_lean_shift_m = 0.065\n",
            "quad_lean_drop_m = 0.020\n",
            "quad_lean_roll_deg = 4.5\n",
            "\n",
            "# Diagnostic telemetry in fp-drivecam.log / fp-drivecam-trace.csv\n",
            "debug_log = false\n",
            "trace_csv = false\n",
        )
    }
}

pub struct ConfigWatcher {
    path: PathBuf,
    mtime: Option<SystemTime>,
    last_poll: Option<Instant>,
    pub current: DriveCamConfig,
}

impl ConfigWatcher {
    pub fn new(ini_path: PathBuf) -> Self {
        if !ini_path.exists() {
            let _ = fs::write(&ini_path, DriveCamConfig::default_ini());
        }
        let mut w = Self {
            path: ini_path,
            mtime: None,
            last_poll: None,
            current: DriveCamConfig::default(),
        };
        w.reload_if_changed(Instant::now(), true);
        w
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn reload_if_changed(&mut self, now: Instant, force: bool) -> bool {
        if !force
            && self
                .last_poll
                .is_some_and(|prev| now.saturating_duration_since(prev).as_secs_f32() < 0.5)
        {
            return false;
        }
        self.last_poll = Some(now);
        let Ok(meta) = fs::metadata(&self.path) else {
            return false;
        };
        let Ok(mtime) = meta.modified() else {
            return false;
        };
        if !force && self.mtime == Some(mtime) {
            return false;
        }
        if let Ok(text) = fs::read_to_string(&self.path) {
            self.current = DriveCamConfig::parse(&text);
            self.mtime = Some(mtime);
            return true;
        }
        false
    }
}
