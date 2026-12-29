use axum::routing::{delete, get, on, patch, put, MethodFilter};
use axum::Router;
use tower::service_fn;

pub mod health;
pub mod payouts;
pub mod refunds;
pub mod testing;

pub fn app() -> Router {
    Router::new()
        .route(
            "/api/payouts",
            get(payouts::list::list).post(payouts::create::create),
        )
        .route(
            "/api/payouts/{id}",
            get(payouts::show::show)
                .put(payouts::replace::replace)
                .patch(payouts::amend::amend)
                .delete(payouts::cancel::cancel),
        )
        .route("/api/payouts/{id}/hold", put(payouts::hold::hold))
        .route("/api/payouts/{id}/note", patch(payouts::note::note))
        .route("/api/payouts/{id}/lines", delete(payouts::clear::clear))
        .route(
            "/api/payouts/{id}/approve",
            on(MethodFilter::POST, payouts::approve::approve),
        )
        .nest("/api/refunds", refunds::routes())
        .nest("/api/schedules", payouts_domain::schedule_routes())
        .merge(health::routes())
        .route_service("/api/export", service_fn(payouts::export::export))
        .nest_service("/files", service_fn(payouts::download::download))
        .fallback(payouts::not_found::not_found)
}
