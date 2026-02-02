use axum::{
    extract::State,
    http::StatusCode,
    response::sse::{Event, Sse},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::{convert::Infallible, sync::Arc};
use tokio_stream::Stream;
use tower_http::cors::CorsLayer;

mod ast;
mod analyzer;
mod language;

use ast::AstParser;
use analyzer::CodeAnalyzer;
use language::Language;

#[derive(Clone)]
struct AppState {
    parser: Arc<AstParser>,
    analyzer: Arc<CodeAnalyzer>,
}

#[derive(Deserialize)]
struct AnalyzeRequest {
    code: String,
    language: String,
}

#[derive(Serialize)]
struct AnalyzeResponse {
    id: String,
    normalized_ast: serde_json::Value,
    static_analysis: StaticAnalysisResult,
}

#[derive(Serialize)]
struct StaticAnalysisResult {
    risk_score: f64,
    risky_parts: Vec<RiskyPart>,
    potential_bugs: Vec<PotentialBug>,
    silent_assumptions: Vec<Assumption>,
}

#[derive(Serialize)]
struct RiskyPart {
    line: usize,
    column: usize,
    reason: String,
    severity: String,
}

#[derive(Serialize)]
struct PotentialBug {
    line: usize,
    column: usize,
    bug_type: String,
    description: String,
    confidence: f64,
}

#[derive(Serialize)]
struct Assumption {
    line: usize,
    assumption: String,
    impact: String,
}

async fn analyze_code(
    State(state): State<AppState>,
    Json(request): Json<AnalyzeRequest>,
) -> Result<Json<AnalyzeResponse>, StatusCode> {
    let language = Language::from_str(&request.language)
        .ok_or(StatusCode::BAD_REQUEST)?;

    let normalized_ast = state
        .parser
        .parse_and_normalize(&request.code, language)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let static_analysis = state
        .analyzer
        .analyze(&request.code, language, &normalized_ast)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let id = uuid::Uuid::new_v4().to_string();

    Ok(Json(AnalyzeResponse {
        id,
        normalized_ast,
        static_analysis,
    }))
}

async fn stream_explanation(
    State(_state): State<AppState>,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    // This would integrate with the Python service for streaming
    // For now, return a simple stream
    let stream = tokio_stream::wrappers::IntervalStream::new(tokio::time::interval(
        std::time::Duration::from_millis(100),
    ))
    .map(move |_| {
        Ok(Event::default().data("Streaming explanation..."))
    });

    Sse::new(stream)
}

#[tokio::main]
async fn main() {
    let parser = Arc::new(AstParser::new());
    let analyzer = Arc::new(CodeAnalyzer::new());

    let state = AppState {
        parser,
        analyzer,
    };

    let app = Router::new()
        .route("/api/analyze", post(analyze_code))
        .route("/api/stream/:id", get(stream_explanation))
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001")
        .await
        .unwrap();
    println!("Rust AST service running on http://0.0.0.0:3001");
    axum::serve(listener, app).await.unwrap();
}
