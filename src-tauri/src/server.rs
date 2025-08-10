use tauri::Manager;
use std::path::PathBuf;
use tower_http::cors::CorsLayer;
use axum::{
    routing::get, Router,
    response::{Html, Json},
    http::{Response, StatusCode},
    body::Body, extract::{Path, State as AxumState}
};

#[derive(Clone)]
struct HttpServerState {
    app_handle: tauri::AppHandle,
}

pub async fn start_http_server(app: tauri::AppHandle) -> Result<String, String> {
    let state = HttpServerState { app_handle: app.clone() };

    let app_router = Router::new()
        .route("/api/progress", get(get_progress))
        .route("/api/advancements", get(get_advancements))
        .route("/api/world", get(get_world_data))
        .route("/overlay", get(serve_overlay))
        .route("/overlay/{uuid}", get(serve_overlay))
        .route("/{*path}", get(serve_asset_dir))
        .with_state(state)
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3030").await.unwrap();
    println!("HTTP server running on http://127.0.0.1:3030");
    axum::serve(listener, app_router).await.unwrap();
    Ok("http://127.0.0.1:3030".to_string())
}

async fn serve_overlay(AxumState(state): AxumState<HttpServerState>) -> Result<Html<String>, StatusCode> {

    if cfg!(debug_assertions) {
        let index_path = PathBuf::from("../build").join("index.html");
        let html_content = tokio::fs::read_to_string(index_path).await.map_err(|_| StatusCode::NOT_FOUND)?;
        return Ok(Html(html_content))
    };

    let asset = state.app_handle.asset_resolver().get("index.html".into()).ok_or(StatusCode::NOT_FOUND)?;
    let html_content = String::from_utf8(asset.bytes.to_vec()).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Html(html_content))
}

async fn serve_asset_dir(
    Path(path): Path<String>,
    AxumState(state): AxumState<HttpServerState>
) -> Result<Response<Body>, StatusCode> {

    if cfg!(debug_assertions) {
        let file_path = PathBuf::from("../build").join(&path);
        let content = tokio::fs::read(file_path).await.map_err(|_| StatusCode::NOT_FOUND)?;
        let content_type = mime_guess::from_path(&path).first_or_octet_stream().to_string();
        return Ok(Response::builder().header("content-type", content_type).body(Body::from(content))
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?)
    }

    let asset = state.app_handle.asset_resolver().get(path.into()).ok_or(StatusCode::NOT_FOUND)?;
    Ok(Response::builder().header("content-type", asset.mime_type).body(Body::from(asset.bytes.to_vec()))
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?)
}

async fn get_progress(AxumState(state): AxumState<HttpServerState>) -> Result<Json<serde_json::Value>, StatusCode> {
    match state.app_handle.state::<crate::State>().read().await.world_data.as_ref() {
        Some(world_data) => Ok(Json(serde_json::to_value(&world_data.progress).unwrap())),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn get_advancements(AxumState(state): AxumState<HttpServerState>) -> Result<Json<serde_json::Value>, StatusCode> {
    match state.app_handle.state::<crate::State>().read().await.advancement_data.as_ref() {
        Some(adv_data) => Ok(Json(serde_json::to_value(&adv_data).unwrap())),
        None => Err(StatusCode::NOT_FOUND),
    }
}

async fn get_world_data(AxumState(state): AxumState<HttpServerState>) -> Result<Json<serde_json::Value>, StatusCode> {
    match state.app_handle.state::<crate::State>().read().await.world_data.as_ref() {
        Some(world_data) => Ok(Json(serde_json::to_value(world_data).unwrap())),
        None => Err(StatusCode::NOT_FOUND),
    }
}