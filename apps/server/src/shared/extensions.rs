use crate::users::User;
use sword::web::Request;

pub trait RequestExt {
	fn user(&self) -> Option<&User>;
}

impl RequestExt for Request {
	fn user(&self) -> Option<&User> {
		self.extensions().get::<User>()
	}
}
