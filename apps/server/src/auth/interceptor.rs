use sword::socketio::*;
use sword::web::*;
use sword::{prelude::*, socketio::OnConnect};

#[derive(Interceptor)]
pub struct SessionCheck;

impl OnRequest for SessionCheck {
	async fn on_request(&self, _req: Request) -> WebInterceptorResult {
		todo!("SessionCheck: validar sesión de Kratos y cargar User local")
	}
}

impl OnConnect for SessionCheck {
	type Error = String;

	async fn on_connect(&self, _socket: SocketContext) -> Result<(), Self::Error> {
		todo!("SessionCheck on_connect: validar sesión de Kratos")
	}
}
