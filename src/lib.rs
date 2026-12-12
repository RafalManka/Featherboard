pub mod auth;
pub mod billing;
pub mod domain;
pub mod email;
pub mod environment;
pub mod error;
pub mod feedback;
mod settings;
mod state;
pub use domain::{models, org, plan, validation};

pub mod web;

pub use state::{AppState, session_store};
pub use web::router::app_router;
pub use web::{router, server, static_assets, templates};
