mod cookies;
mod database;
mod errors;
mod extensions;
mod id;

use database::DatabaseConfig;
use sword::prelude::*;

pub use self::cookies::CookieManager;
pub use self::database::{Database, TransactionManager, Tx};
pub use self::errors::*;
pub use self::extensions::*;
pub use self::id::{Entity, Id};

pub struct SharedModule;

impl Module for SharedModule {
	async fn register_providers(config: &Config, providers: &ProviderRegistry) {
		let db_config = config.expect::<DatabaseConfig>();
		let database = Database::new(db_config).await;

		providers.register(database);
	}

	fn register_components(components: &ComponentRegistry) {
		components.register::<TransactionManager>();
		components.register::<CookieManager>();
	}
}
