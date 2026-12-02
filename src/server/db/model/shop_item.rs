use std::collections::HashMap;

use serde::{Deserialize, Serialize,Deserializer};
use crate::server::db::model::{category::Category, pb::PocketBase, producer::Producer, tag::Tag};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pictures {
    pub pictures: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopItem {
    #[serde(flatten)]
    pub base: PocketBase,
    pub id: String,
    pub title: String,
    pub category: Option<String>,
    pub producer: Option<String>,
    pub description: String,
    pub images: Vec<String>,
    pub price: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopItemView {
    #[serde(flatten)]
    pub base: PocketBase,
    pub id: String,
    pub title: String,
    pub sub_title: Option<String>,
    pub price: u32,
    pub producer: Option<String>,
    pub category: Option<String>,
    pub description: String,
    pub specification: Option<Vec<(String, String)>>,
    pub images: Vec<String>
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimilarShopItemView {
    #[serde(flatten)]
    pub base: PocketBase,
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub price: u32,
    pub producer: Option<String>,
    pub category: Option<String>,
    pub images: Vec<String>
}