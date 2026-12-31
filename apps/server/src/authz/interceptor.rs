use crate::{
	authz::{AuthzAction, AuthzService},
	users::UserRepository,
};

use std::sync::Arc;
use sword::prelude::*;
use sword::web::*;

#[derive(Interceptor)]
pub struct AuthzGuard {
	authz: Arc<AuthzService>,
	users: Arc<UserRepository>,
}

impl OnRequestWithConfig<AuthzAction> for AuthzGuard {
	async fn on_request(&self, _: AuthzAction, req: Request) -> WebInterceptorResult {
		let _ = req.method().to_string();
		let _ = req.uri();

		req.next().await
	}
}
