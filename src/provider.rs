use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::Cuttly;

/// The package configuration, read from `CUTTLY_API_KEY` and `CUTTLY_TEAM_API_KEY`.
///
/// Override it in your application's `with_config` callback:
///
/// ```ignore
/// config.section_mut::<cuttly::CuttlyConfig>().key = "my-key".into();
/// ```
#[derive(Debug, Clone, Default)]
pub struct CuttlyConfig {
    /// The Regular API key.
    pub key: String,
    /// The Team API key.
    pub team_key: String,
}

/// Registers [`CuttlyConfig`] and the [`Cuttly`] singleton.
pub struct CuttlyServiceProvider;

impl ServiceProvider for CuttlyServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(CuttlyConfig {
            key: env.get("CUTTLY_API_KEY").unwrap_or_default(),
            team_key: env.get("CUTTLY_TEAM_API_KEY").unwrap_or_default(),
        });
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(async |app| {
            let config = app.config().section::<CuttlyConfig>();

            Ok(Cuttly::new(config.key.clone(), config.team_key.clone()))
        });
    }
}
