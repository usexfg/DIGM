use std::sync::{Arc, Mutex};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use tower_http::cors::{Any, CorsLayer};

use crate::DigmCore;
use crate::farcaster::{CastLookupError, SnapchainClient};

#[derive(Clone)]
pub struct ApiState {
    pub core: Arc<Mutex<DigmCore>>,
    pub snapchain: Option<Arc<SnapchainClient>>,
}

#[derive(Serialize)]
struct BalanceResponse {
    para: u128,
    vox: u64,
    cura: u64,
    digm_held: u64,
    digm_unspent: u64,
    singles_remaining: u64,
}

pub async fn start_api_server(core: Arc<Mutex<DigmCore>>, port: u16) {
    let snapchain = std::env::var("PARADIO_SNAPCHAIN_URL")
        .ok()
        .filter(|url| !url.trim().is_empty())
        .map(|url| Arc::new(SnapchainClient::new(url)));
    let state = ApiState { core, snapchain };
    let cors = CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any);

    let app = Router::new()
        .route("/api/digm/address", get(get_address))
        .route("/api/digm/balance/:address", get(get_balance))
        .route("/api/digm/single-pools", get(get_single_pools))
        .route("/api/digm/album-rankings", get(get_album_rankings))
        .route("/api/digm/state-root", get(get_state_root))
        .route("/api/digm/guardians", get(get_guardians))
        .route("/api/digm/stake-album", post(stake_album))
        .route("/api/digm/stake-single", post(stake_single))
        .route("/api/digm/unstake-single", post(unstake_single_route))
        .route("/api/digm/unstake-album", post(unstake_album_route))
        .route("/api/digm/purchase-album", post(purchase_album))
        .route("/api/digm/browse", post(can_browse))
        .route("/api/digm/anchor", post(anchor_state))
        .route("/api/digm/sync", post(sync_node))
        .route("/api/digm/create-album", post(create_album))
        .route("/api/digm/earn-para", post(earn_para_route))
        .route("/api/digm/stream-payment", post(stream_payment_route))
        .route("/api/digm/charge-browsing", post(charge_browsing_route))
        .route("/api/digm/vote-single", post(vote_single_route))
        .route("/api/digm/close-epoch", post(close_epoch_route))
        .route("/api/digm/next-pcm-frame", get(next_pcm_frame_route))
        .route("/api/digm/create-station", post(create_station_route))
        .route("/api/digm/curator-stations/:address", get(get_curator_stations_route))
        .route("/api/digm/curator-vibe", post(update_curator_vibe_route))
        .route("/api/digm/curator-vibe/:address", get(get_curator_vibe_route))
        .route("/api/digm/curator-playlist", post(set_curator_playlist_route))
        .route("/api/digm/curator-playlist/:address", get(get_curator_playlist_route))
        .route("/api/digm/parapay/begin", post(parapay_begin_route))
        .route("/api/digm/parapay/tick", post(parapay_tick_route))
        .route("/api/digm/parapay/boost", post(parapay_boost_route))
        .route("/api/digm/parapay/end", post(parapay_end_route))
        .route("/api/digm/digm/acquire-heat", post(acquire_digm_heat_route))
        .route("/api/digm/digm/acquire-xfg", post(acquire_digm_xfg_route))
        .route("/api/digm/digm/consume", post(consume_digm_route))
        .route("/api/digm/digm/pool-stats", get(digm_pool_stats_route))
        .route("/api/digm/digm/singles-remaining", get(singles_remaining_route))
        .route("/api/digm/digm/unspent/:address", get(unspent_digm_route))
        .route("/api/digm/stations-remaining/:address", get(stations_remaining_route))
        .route("/api/farcaster/casts/:fid/:hash", get(farcaster_cast_route))
        .layer(cors)
        .with_state(state);

    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    println!("DIGM API server starting on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn farcaster_cast_route(
    State(state): State<ApiState>,
    Path((fid, hash)): Path<(u64, String)>,
) -> Result<Json<crate::farcaster::CastReference>, StatusCode> {
    let client = state.snapchain.ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    client.cast_by_id(fid, &hash).await.map(Json).map_err(|error| match error {
        CastLookupError::InvalidId => StatusCode::BAD_REQUEST,
        CastLookupError::NotFound => StatusCode::NOT_FOUND,
        CastLookupError::Upstream => StatusCode::BAD_GATEWAY,
    })
}

#[derive(Deserialize)]
struct StakeAlbumRequest {
    address: String,
    album_id: String,
    amount: u64,
}

#[derive(Deserialize)]
struct StakeSingleRequest {
    address: String,
    track_id: String,
    album_id: String,
    amount: u64,
}

#[derive(Deserialize)]
struct UnstakeSingleRequest {
    address: String,
    track_id: String,
}

#[derive(Deserialize)]
struct UnstakeAlbumRequest {
    address: String,
    album_id: String,
}

#[derive(Deserialize)]
struct PurchaseAlbumRequest {
    address: String,
    album_id: String,
    amount: u64,
}

#[derive(Deserialize)]
struct BrowseRequest {
    address: String,
    album_id: String,
}

#[derive(Deserialize)]
struct CreateAlbumRequest {
    album_id: String,
    title: String,
    price: u64,
    preview_singles: Vec<String>,
}

#[derive(Deserialize)]
struct EarnParaRequest {
    address: String,
    amount: u64,
}

#[derive(Deserialize)]
struct StreamPaymentRequest {
    from: String,
    to: String,
    amount: u64,
}

#[derive(Deserialize)]
struct ChargeBrowsingRequest {
    address: String,
    track_duration_secs: u64,
    played_secs: u64,
}

#[derive(Deserialize)]
struct VoteSingleRequest {
    address: String,
    track_id: String,
}

#[derive(Deserialize)]
struct CreateStationRequest {
    curator: String,
    station_id: String,
    name: String,
    description: String,
    tracks: Vec<String>,
}

#[derive(Deserialize)]
struct UpdateVibeRequest {
    address: String,
    vibe: String,
}

#[derive(Deserialize)]
struct SetPlaylistRequest {
    address: String,
    tracks: Vec<String>,
}

async fn earn_para_route(State(state): State<ApiState>, Json(req): Json<EarnParaRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    core.earn_para(req.address, req.amount as u128);
    Ok(Json(serde_json::json!({ "status": "ok" })))
}

async fn stream_payment_route(State(state): State<ApiState>, Json(req): Json<StreamPaymentRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.stream_payment(req.from, req.to, req.amount as u128) {
        Ok(()) => Ok(Json(serde_json::json!({ "status": "ok" }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn charge_browsing_route(State(state): State<ApiState>, Json(req): Json<ChargeBrowsingRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.charge_browsing_play(req.address, req.track_duration_secs, req.played_secs) {
        Ok(cost) => Ok(Json(serde_json::json!({ "status": "ok", "cost": cost }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn vote_single_route(State(state): State<ApiState>, Json(req): Json<VoteSingleRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.vote_for_single(req.address, req.track_id) {
        Ok(()) => Ok(Json(serde_json::json!({ "status": "ok" }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn close_epoch_route(State(state): State<ApiState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    core.close_epoch();
    Ok(Json(serde_json::json!({ "status": "ok" })))
}

async fn get_address(State(state): State<ApiState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    Ok(Json(serde_json::json!({ "address": core.get_address(0) })))
}

async fn get_balance(State(state): State<ApiState>, Path(address): Path<String>) -> Result<Json<BalanceResponse>, StatusCode> {
    let core = state.core.lock().unwrap();
    Ok(Json(BalanceResponse {
        para: core.get_para_balance(address.clone()),
        vox: core.get_vox_balance(address.clone()),
        cura: core.get_cura_balance(address.clone()),
        digm_held: core.get_unspent_digm(address.clone()),
        digm_unspent: core.get_unspent_digm(address.clone()),
        singles_remaining: core.singles_remaining(),
    }))
}

async fn get_single_pools(State(state): State<ApiState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    let json_str = core.get_single_pools();
    let value: serde_json::Value = serde_json::from_str(&json_str).unwrap_or(serde_json::json!([]));
    Ok(Json(value))
}

async fn get_album_rankings(State(state): State<ApiState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    let json_str = core.get_album_rankings();
    let value: serde_json::Value = serde_json::from_str(&json_str).unwrap_or(serde_json::json!([]));
    Ok(Json(value))
}

async fn get_state_root(State(state): State<ApiState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    Ok(Json(serde_json::json!({ "root": core.get_state_root() })))
}

async fn get_guardians(State(state): State<ApiState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    Ok(Json(serde_json::json!({
        "guardians": core.get_guardians(),
        "threshold": core.get_recovery_threshold()
    })))
}

async fn stake_album(State(state): State<ApiState>, Json(req): Json<StakeAlbumRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.stake_album(req.address, req.album_id, req.amount) {
        Ok(()) => Ok(Json(serde_json::json!({ "status": "ok" }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn stake_single(State(state): State<ApiState>, Json(req): Json<StakeSingleRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.stake_single(req.address, req.track_id, req.album_id, req.amount) {
        Ok(()) => Ok(Json(serde_json::json!({ "status": "ok" }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn unstake_single_route(State(state): State<ApiState>, Json(req): Json<UnstakeSingleRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.unstake_single(req.address, req.track_id) {
        Ok(returned) => Ok(Json(serde_json::json!({ "status": "ok", "returned_para": returned }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn unstake_album_route(State(state): State<ApiState>, Json(req): Json<UnstakeAlbumRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.unstake_album(req.address, req.album_id) {
        Ok(returned) => Ok(Json(serde_json::json!({ "status": "ok", "returned_para": returned }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn purchase_album(State(state): State<ApiState>, Json(req): Json<PurchaseAlbumRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.purchase_album(req.address, req.album_id, req.amount) {
        Ok(()) => Ok(Json(serde_json::json!({ "status": "ok" }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn can_browse(State(state): State<ApiState>, Json(req): Json<BrowseRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    let can = core.can_browse_album(req.address, req.album_id);
    Ok(Json(serde_json::json!({ "can_browse": can })))
}

async fn anchor_state(State(state): State<ApiState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.anchor_state() {
        Ok(tx) => Ok(Json(serde_json::json!({ "status": "ok", "tx_hash": tx }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn sync_node(State(state): State<ApiState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.sync_node() {
        Ok(()) => Ok(Json(serde_json::json!({ "status": "ok" }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn create_album(State(state): State<ApiState>, Json(req): Json<CreateAlbumRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.create_album(req.album_id, req.title, req.price, req.preview_singles) {
        Ok(()) => Ok(Json(serde_json::json!({ "status": "ok" }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn next_pcm_frame_route(State(state): State<ApiState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.next_pcm_frame() {
        Ok(frame) => Ok(Json(serde_json::json!({ "status": "ok", "frame": frame }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "eos", "message": e }))),
    }
}

// --- Station routes ---

async fn create_station_route(State(state): State<ApiState>, Json(req): Json<CreateStationRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.create_station(req.curator, req.station_id, req.name, req.description, req.tracks) {
        Ok(()) => Ok(Json(serde_json::json!({ "status": "ok" }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn get_curator_stations_route(State(state): State<ApiState>, Path(address): Path<String>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    let json_str = core.get_curator_stations(address);
    let value: serde_json::Value = serde_json::from_str(&json_str).unwrap_or(serde_json::json!([]));
    Ok(Json(value))
}

async fn stations_remaining_route(State(state): State<ApiState>, Path(address): Path<String>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    let remaining = core.curator_stations_remaining(address);
    Ok(Json(serde_json::json!({ "remaining": remaining, "max": 10 })))
}

async fn update_curator_vibe_route(State(state): State<ApiState>, Json(req): Json<UpdateVibeRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.update_curator_vibe(req.address, req.vibe) {
        Ok(()) => Ok(Json(serde_json::json!({ "status": "ok" }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn get_curator_vibe_route(State(state): State<ApiState>, Path(address): Path<String>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    let vibe = core.get_curator_vibe(address);
    Ok(Json(serde_json::json!({ "vibe": vibe })))
}

async fn set_curator_playlist_route(State(state): State<ApiState>, Json(req): Json<SetPlaylistRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.set_curator_playlist(req.address, req.tracks) {
        Ok(()) => Ok(Json(serde_json::json!({ "status": "ok" }))),
        Err(e) => Ok(Json(serde_json::json!({ "status": "error", "message": e }))),
    }
}

async fn get_curator_playlist_route(State(state): State<ApiState>, Path(address): Path<String>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    let json_str = core.get_curator_playlist(address);
    let value: serde_json::Value = serde_json::from_str(&json_str).unwrap_or(serde_json::json!([]));
    Ok(Json(value))
}

// --- ParaPay routes ---

#[derive(Deserialize)]
struct ParapayBeginRequest {
    track_length_sec: u32,
    #[serde(default)]
    curator_present: bool,
}

#[derive(Deserialize)]
struct ParapayTickRequest {
    stream_id: String,
    pos_sec: u32,
}

#[derive(Deserialize)]
struct ParapayEndRequest {
    stream_id: String,
    #[serde(default)]
    skipped: bool,
}

async fn parapay_begin_route(State(state): State<ApiState>, Json(req): Json<ParapayBeginRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.parapay_begin_simple(req.track_length_sec) {
        Ok(stream_id) => Ok(Json(serde_json::json!({ "stream_id": stream_id }))),
        Err(e) => Ok(Json(serde_json::json!({ "error": e }))),
    }
}

async fn parapay_tick_route(State(state): State<ApiState>, Json(req): Json<ParapayTickRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.parapay_tick(req.stream_id, req.pos_sec) {
        Ok(()) => Ok(Json(serde_json::json!({ "status": "ok" }))),
        Err(e) => Ok(Json(serde_json::json!({ "error": e }))),
    }
}

#[derive(Deserialize)]
struct ParapayBoostRequest {
    stream_id: String,
}

async fn parapay_boost_route(State(state): State<ApiState>, Json(req): Json<ParapayBoostRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.parapay_boost(req.stream_id) {
        Ok(presses) => Ok(Json(serde_json::json!({ "presses": presses }))),
        Err(e) => Ok(Json(serde_json::json!({ "error": e }))),
    }
}

async fn parapay_end_route(State(state): State<ApiState>, Json(req): Json<ParapayEndRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.parapay_end(req.stream_id, req.skipped) {
        Ok(()) => Ok(Json(serde_json::json!({ "status": "ok" }))),
        Err(e) => Ok(Json(serde_json::json!({ "error": e }))),
    }
}

// --- DIGM token / anti-spam gate routes ---

#[derive(Deserialize)]
struct DigmAddressRequest {
    address: String,
}

async fn acquire_digm_heat_route(State(state): State<ApiState>, Json(req): Json<DigmAddressRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.acquire_digm_heat(req.address) {
        Ok(slot) => Ok(Json(serde_json::json!({ "slot": slot, "status": "ok", "pool": "HEAT" }))),
        Err(e) => Ok(Json(serde_json::json!({ "error": e }))),
    }
}

async fn acquire_digm_xfg_route(State(state): State<ApiState>, Json(req): Json<DigmAddressRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.acquire_digm_xfg(req.address) {
        Ok(held) => Ok(Json(serde_json::json!({ "tokens_held": held, "status": "ok", "pool": "XFG" }))),
        Err(e) => Ok(Json(serde_json::json!({ "error": e }))),
    }
}

async fn consume_digm_route(State(state): State<ApiState>, Json(req): Json<DigmAddressRequest>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    match core.consume_held_digm(req.address) {
        Ok(slot) => Ok(Json(serde_json::json!({ "slot": slot, "status": "ok" }))),
        Err(e) => Ok(Json(serde_json::json!({ "error": e }))),
    }
}

async fn digm_pool_stats_route(State(state): State<ApiState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    let stats = core.digm_pool_stats();
    let value: serde_json::Value = serde_json::from_str(&stats).unwrap_or(serde_json::json!({}));
    Ok(Json(value))
}

async fn unspent_digm_route(State(state): State<ApiState>, Path(address): Path<String>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    let unspent = core.get_unspent_digm(address);
    Ok(Json(serde_json::json!({ "unspent": unspent })))
}

async fn singles_remaining_route(State(state): State<ApiState>) -> Result<Json<serde_json::Value>, StatusCode> {
    let core = state.core.lock().unwrap();
    let remaining = core.singles_remaining();
    let full = core.is_single_catalogue_full();
    Ok(Json(serde_json::json!({ "remaining": remaining, "full": full, "max": 10000 })))
}
