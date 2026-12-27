use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

#[derive(Default, Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Settings {
    pub delays: BTreeMap<u16, u16>,
}

impl Settings {
    pub fn validate(&self) -> Result<(), String> {
        for (&code, &delay) in &self.delays {
            if !matches!(code,0..=51 | 53 | 117 | 123..=126) || !(1..=250).contains(&delay) {
                return Err("Choose a supported key and a delay between 1 and 250 ms.".into());
            }
        }
        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.to_string()),
        };
        let settings: Self = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        settings.validate()?;
        Ok(settings)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        self.validate()?;
        let data = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        let tmp = path.with_extension("tmp");
        fs::create_dir_all(path.parent().ok_or("Missing settings directory")?)
            .and_then(|_| fs::write(&tmp, data))
            .and_then(|_| fs::rename(tmp, path))
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_and_reject_invalid_updates() {
        let dir = std::env::temp_dir().join(format!("unchatter-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        assert_eq!(Settings::load(&path).unwrap(), Settings::default());
        let valid = Settings {
            delays: [(0, 40), (49, 250)].into(),
        };
        valid.save(&path).unwrap();
        for entry in [(49, 0), (49, 251), (999, 1)] {
            assert!(
                Settings {
                    delays: [entry].into()
                }
                .save(&path)
                .is_err()
            );
        }
        assert_eq!(Settings::load(&path).unwrap(), valid);
        fs::write(&path, "{").unwrap();
        assert!(Settings::load(&path).is_err());
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
