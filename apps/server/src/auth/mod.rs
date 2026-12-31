mod interceptor;

use sword::prelude::*;

pub use interceptor::SessionCheck;

pub struct AuthModule;

impl Module for AuthModule {}
