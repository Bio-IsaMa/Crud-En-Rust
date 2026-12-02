use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Html,
    routing::{delete, get, post, put},
    Json, Router,
};
use futures::stream::TryStreamExt;
use mongodb::{
    bson::{doc, oid::ObjectId},
    options::{ClientOptions, ServerApi, ServerApiVersion},
    Client, Collection,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};

// ==========================================
// 1. MODELOS
// ==========================================
#[derive(Debug, Serialize, Deserialize, Clone)]
struct Videogame {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    id: Option<ObjectId>,
    title: String,
    platform: String,
    price: f64,
    stock: i32,
    genre: String,
}

#[derive(Debug, Deserialize)]
struct CreateVideogame {
    title: String,
    platform: String,
    price: f64,
    stock: i32,
    genre: String,
}

#[derive(Clone)]
struct AppState {
    collection: Collection<Videogame>,
}

// ==========================================
// 2. RUTAS DEL SERVIDOR (API)
// ==========================================

// GET: Obtener todos los videojuegos
async fn get_videogames(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<Videogame>>, StatusCode> {
    let mut cursor = state
        .collection
        .find(doc! {})
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut games = Vec::new();
    while let Some(game) = cursor
        .try_next()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    {
        games.push(game);
    }
    Ok(Json(games))
}

// POST: Crear un videojuego nuevo
async fn create_videogame(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateVideogame>,
) -> Result<StatusCode, StatusCode> {
    let new_game = Videogame {
        id: None,
        title: payload.title,
        platform: payload.platform,
        price: payload.price,
        stock: payload.stock,
        genre: payload.genre,
    };
    state
        .collection
        .insert_one(&new_game)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::CREATED)
}

// PUT: Actualizar un videojuego existente
async fn update_videogame(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<Videogame>,
) -> Result<StatusCode, StatusCode> {
    let obj_id = ObjectId::parse_str(&id).map_err(|_| StatusCode::BAD_REQUEST)?;

    let updated_game = doc! {
        "$set": {
            "title": payload.title,
            "platform": payload.platform,
            "price": payload.price,
            "stock": payload.stock,
            "genre": payload.genre,
        }
    };

    state
        .collection
        .update_one(doc! { "_id": obj_id }, updated_game)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(StatusCode::OK)
}

// DELETE: Eliminar un videojuego por su ID
async fn delete_videogame(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let obj_id = ObjectId::parse_str(&id).map_err(|_| StatusCode::BAD_REQUEST)?;
    state
        .collection
        .delete_one(doc! { "_id": obj_id })
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(StatusCode::OK)
}

// Servir la página web (HTML + JS)
async fn serve_frontend() -> Html<&'static str> {
    Html(include_str!("index.html"))
}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Conexión a MongoDB Atlas
    let uri = "mongodb://dixonleon442_db_user:1FtvxaPWkCTq2hDR@ac-xg830xk-shard-00-00.ga4psur.mongodb.net:27017,ac-xg830xk-shard-00-01.ga4psur.mongodb.net:27017,ac-xg830xk-shard-00-02.ga4psur.mongodb.net:27017/?ssl=true&replicaSet=atlas-afx6i8-shard-0&authSource=admin&retryWrites=true&w=majority";

    let mut client_options = ClientOptions::parse(uri).await?;
    let server_api = ServerApi::builder().version(ServerApiVersion::V1).build();
    client_options.server_api = Some(server_api);

    let client = Client::with_options(client_options)?;
    let db = client.database("tienda_videojuegos");
    let collection: Collection<Videogame> = db.collection("videogames");

    let shared_state = Arc::new(AppState { collection });

    // Configurar CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    
    let app = Router::new()
        .route("/", get(serve_frontend))
        .route(
            "/api/videogames",
            get(get_videogames).post(create_videogame),
        )
        .route(
            "/api/videogames/:id",
            delete(delete_videogame).put(update_videogame),
        )
        .layer(cors)
        .with_state(shared_state);

    // Iniciar el servidor en el puerto 3000
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .unwrap();
    println!("🚀 Servidor web corriendo en: http://localhost:3000");
    axum::serve(listener, app).await.unwrap();

    Ok(())
}