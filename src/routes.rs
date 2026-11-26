use crate::{
    auth::require_auth,
    constants::routes,
    handlers::{
        admin, admin_create_post, admin_delete_post, admin_edit_post, admin_new_post, admin_posts,
        admin_publish_post, admin_unpublish_post, admin_update_post, blog_post, home, login_page,
        login_user,
    },
    state::AppState,
};
use axum::{
    Router,
    routing::{get, post},
};

pub fn public_routes() -> Router<AppState> {
    Router::new()
        .route(routes::HOME, get(home))
        .route(routes::BLOG_POST, get(blog_post))
        // To implement:
        // /tags
        // /tags/{slug}
        .route(
            routes::LOGIN,
            get(login_page).post(login_user),
        )
}

pub fn protected_routes(state: AppState) -> Router<AppState> {
    Router::new()
        .route(routes::ADMIN, get(admin))
        .route(
            routes::ADMIN_POSTS,
            get(admin_posts).post(admin_create_post),
        )
        .route(routes::ADMIN_NEW_POST, get(admin_new_post))
        .route(
            routes::ADMIN_POST,
            get(admin_edit_post).post(admin_update_post),
        )
        .route(
            routes::ADMIN_DELETE_POST,
            post(admin_delete_post),
        )
        .route(
            routes::ADMIN_PUBLISH_POST,
            post(admin_publish_post),
        )
        .route(
            routes::ADMIN_UNPUBLISH_POST,
            post(admin_unpublish_post),
        )
        .layer(axum::middleware::from_fn_with_state(state, require_auth))
}
