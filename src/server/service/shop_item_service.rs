use leptos::{server, server_fn::{ServerFnError, codec::Streaming}};

use crate::server::db::{db_client::{get_collection, get_one}, model::{category, shop_item::{ShopItem, ShopItemView, SimilarShopItemView}}};

#[server]
pub async fn get_shop_items() -> Result<Vec<ShopItem>, ServerFnError<String>> {
    get_collection::<ShopItem>("shop_item", None)
        .await
        .map_err(|e| ServerFnError::ServerError(e.to_string()))
}

#[server]
pub async fn get_similar_shop_items() -> Result<Vec<SimilarShopItemView>, ServerFnError<String>> {
    get_collection::<SimilarShopItemView>("similar_products_view", None)
        .await
        .map_err(|e| ServerFnError::ServerError(e.to_string()))
}

#[server]
pub async fn get_shop_item_view_by_id(
    id: String,
) -> Result<ShopItemView, ServerFnError<String>> {
    get_one("shop_item_view", &id, None)
    .await
    .map_err(ServerFnError::ServerError)
}

