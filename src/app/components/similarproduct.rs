use leptos::{IntoView, component, view};
use leptos::prelude::*;
use leptos_router::components::A;
use serde::{Deserialize, Serialize};
use crate::server::db::model::shop_item::SimilarShopItemView;

#[component]
pub fn SimilarProduct(
    product: SimilarShopItemView
) -> impl IntoView { 
    let url = format!("/store/{}", product.id);

    view! {
        <A href=url attr:class="similar-product">
            <div class="sp-img-container">
                {
                    let image = product.images.first();
                    match image {
                        Some(image) => {
                            view! {
                                <img
                                    class="sp-img"
                                    src=format!(
                                        "http://localhost:8090/api/files/{}/{}/{}",
                                        product.base.collection_id,
                                        product.id,
                                        image.clone(),
                                    )
                                    loading="lazy"
                                />
                            }
                                .into_any()
                        }
                        None => {
                            view! {
                                <div class="sp-img f-center">
                                    <p>"Brak zdjęcia"</p>
                                </div>

                            }
                                .into_any()
                        }
                    }
                }
            </div>
            <div class="sp-content">
                <div class="header">
                    <h3 class="sp-title">{product.title}</h3>
                </div>
                <div class="price-container">
                    <span class="prie-text-1">"CENA:"</span>
                    <span class="prie-text-2">{product.price}{" netto PLN"}</span>
                </div>
            </div>
        </A>

    }
}