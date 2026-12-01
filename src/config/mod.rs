use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use rust_decimal::{dec, Decimal};
use serde::Deserialize;
use thiserror::Error;

use crate::app::parse_pt_br_decimal;
use crate::domain::{
    RateBasis, MAX_ANNUAL_RATE_PCT, MAX_CASHBACK_PCT, MAX_RATE_PCT,
};

pub const DEFAULT_ANNUAL_CDI_PCT: Decimal = dec!(14.25);
pub const DEFAULT_MONTHLY_NET_RATE_PCT: Decimal = dec!(0.85);
pub const DEFAULT_CASHBACK_PCT: Decimal = dec!(1.00);

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Erro ao ler arquivo de configuração '{path}': {source}")]
    ReadFailed {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Erro ao interpretar TOML em '{path}': {source}")]
    ParseFailed {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("Perfil '{0}' não encontrado na configuração")]
    ProfileNotFound(String),
    #[error("Valor inválido no perfil '{profile}' ({field}): {reason}")]
    InvalidProfileValue {
        profile: String,
        field: &'static str,
        reason: &'static str,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedProfile {
    pub name: String,
    pub rate_basis: RateBasis,
    pub rate_pct: Decimal,
    pub apply_ir: bool,
    pub cashback_pct: Decimal,
}

#[derive(Debug, Clone, Default)]
pub struct AppConfig {
    pub default_profile: Option<String>,
    pub profiles: Vec<ResolvedProfile>,
}

#[derive(Debug, Deserialize)]
struct RawConfig {
    default_profile: Option<String>,
    #[serde(default)]
    profiles: BTreeMap<String, RawProfile>,
}

#[derive(Debug, Deserialize)]
struct RawProfile {
    annual_cdi_pct: Option<toml::Value>,
    monthly_net_rate_pct: Option<toml::Value>,
    apply_ir: Option<bool>,
    cashback_pct: Option<toml::Value>,
}

pub fn default_config_path() -> Option<PathBuf> {
    if let Ok(override_path) = std::env::var("PAYCALC_CONFIG") {
        let trimmed = override_path.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    ProjectDirs::from("", "", "paycalc").map(|dirs| dirs.config_dir().join("config.toml"))
}

pub fn load_default_config() -> Result<AppConfig, ConfigError> {
    match default_config_path() {
        Some(path) => load_from_path(&path),
        None => Ok(AppConfig::default()),
    }
}

pub fn load_from_path(path: &Path) -> Result<AppConfig, ConfigError> {
    if !path.exists() {
        return Ok(AppConfig::default());
    }

    let content = fs::read_to_string(path).map_err(|source| ConfigError::ReadFailed {
        path: path.to_path_buf(),
        source,
    })?;

    let raw: RawConfig = toml::from_str(&content).map_err(|source| ConfigError::ParseFailed {
        path: path.to_path_buf(),
        source,
    })?;

    let mut profiles = Vec::with_capacity(raw.profiles.len());
    for (name, raw_profile) in raw.profiles {
        let (rate_basis, rate_pct, apply_ir) = if let Some(val) = raw_profile.annual_cdi_pct {
            let annual = parse_toml_decimal(&val, &name, "annual_cdi_pct")?;
            if annual < Decimal::ZERO || annual > MAX_ANNUAL_RATE_PCT {
                return Err(ConfigError::InvalidProfileValue {
                    profile: name,
                    field: "annual_cdi_pct",
                    reason: "deve estar entre 0 e 200",
                });
            }
            (RateBasis::AnnualGross, annual, raw_profile.apply_ir.unwrap_or(true))
        } else if let Some(val) = raw_profile.monthly_net_rate_pct {
            let monthly = parse_toml_decimal(&val, &name, "monthly_net_rate_pct")?;
            if monthly < Decimal::ZERO || monthly > MAX_RATE_PCT {
                return Err(ConfigError::InvalidProfileValue {
                    profile: name,
                    field: "monthly_net_rate_pct",
                    reason: "deve estar entre 0 e 50",
                });
            }
            (RateBasis::MonthlyNet, monthly, raw_profile.apply_ir.unwrap_or(false))
        } else {
            (
                RateBasis::AnnualGross,
                DEFAULT_ANNUAL_CDI_PCT,
                raw_profile.apply_ir.unwrap_or(true),
            )
        };

        let cashback_pct = match raw_profile.cashback_pct {
            Some(val) => parse_toml_decimal(&val, &name, "cashback_pct")?,
            None => DEFAULT_CASHBACK_PCT,
        };
        if cashback_pct < Decimal::ZERO || cashback_pct > MAX_CASHBACK_PCT {
            return Err(ConfigError::InvalidProfileValue {
                profile: name,
                field: "cashback_pct",
                reason: "deve estar entre 0 e 50",
            });
        }

        profiles.push(ResolvedProfile {
            name,
            rate_basis,
            rate_pct,
            apply_ir,
            cashback_pct,
        });
    }

    Ok(AppConfig {
        default_profile: raw.default_profile,
        profiles,
    })
}

impl AppConfig {
    pub fn find_profile(&self, name: &str) -> Option<&ResolvedProfile> {
        self.profiles.iter().find(|p| p.name == name)
    }

    pub fn resolve_profile(
        &self,
        requested: Option<&str>,
    ) -> Result<Option<ResolvedProfile>, ConfigError> {
        if let Some(name) = requested {
            return self
                .find_profile(name)
                .cloned()
                .ok_or_else(|| ConfigError::ProfileNotFound(name.to_string()))
                .map(Some);
        }

        if let Some(ref default_name) = self.default_profile {
            return self
                .find_profile(default_name)
                .cloned()
                .ok_or_else(|| ConfigError::ProfileNotFound(default_name.clone()))
                .map(Some);
        }

        Ok(None)
    }
}

fn parse_toml_decimal(
    value: &toml::Value,
    profile: &str,
    field: &'static str,
) -> Result<Decimal, ConfigError> {
    let raw = match value {
        toml::Value::String(s) => s.clone(),
        toml::Value::Integer(i) => i.to_string(),
        toml::Value::Float(f) => f.to_string(),
        _ => {
            return Err(ConfigError::InvalidProfileValue {
                profile: profile.to_string(),
                field,
                reason: "esperado número ou string numérica",
            });
        }
    };

    parse_pt_br_decimal(&raw).map_err(|reason| ConfigError::InvalidProfileValue {
        profile: profile.to_string(),
        field,
        reason,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn missing_file_returns_empty_config() {
        let cfg = load_from_path(Path::new("/tmp/paycalc_nonexistent_test_config.toml")).unwrap();
        assert!(cfg.profiles.is_empty());
        assert_eq!(cfg.default_profile, None);
    }

    #[test]
    fn parses_v2_annual_and_v1_monthly_profiles() {
        let mut file = NamedTempFile::new().unwrap();
        std::io::Write::write_all(
            &mut file,
            br#"
default_profile = "xp"

[profiles.xp]
annual_cdi_pct = "14,25"
apply_ir = true
cashback_pct = "1,00"

[profiles.lci]
annual_cdi_pct = 12.0
apply_ir = false
cashback_pct = 1.5

[profiles.legacy]
monthly_net_rate_pct = 0.85
cashback_pct = "1,00"
"#,
        )
        .unwrap();

        let cfg = load_from_path(file.path()).unwrap();
        assert_eq!(cfg.profiles.len(), 3);

        let xp = cfg.resolve_profile(None).unwrap().unwrap();
        assert_eq!(xp.name, "xp");
        assert_eq!(xp.rate_basis, RateBasis::AnnualGross);
        assert_eq!(xp.rate_pct, dec!(14.25));
        assert!(xp.apply_ir);

        let lci = cfg.resolve_profile(Some("lci")).unwrap().unwrap();
        assert_eq!(lci.rate_basis, RateBasis::AnnualGross);
        assert!(!lci.apply_ir);

        let legacy = cfg.resolve_profile(Some("legacy")).unwrap().unwrap();
        assert_eq!(legacy.rate_basis, RateBasis::MonthlyNet);
        assert_eq!(legacy.rate_pct, dec!(0.85));
        assert!(!legacy.apply_ir);
    }

    #[test]
    fn rejects_out_of_range_profile_values() {
        let mut file = NamedTempFile::new().unwrap();
        std::io::Write::write_all(
            &mut file,
            br#"
[profiles.bad]
annual_cdi_pct = 250
cashback_pct = 1
"#,
        )
        .unwrap();

        let err = load_from_path(file.path()).unwrap_err();
        assert!(matches!(err, ConfigError::InvalidProfileValue { .. }));
    }
}
