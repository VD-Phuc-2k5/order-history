mod application;
mod commands;
mod domain;
mod infrastructure;

use std::sync::Arc;

use application::ShopService;
use infrastructure::CassandraShopRepository;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = dotenvy::dotenv();
    let repository = Arc::new(CassandraShopRepository::from_env());
    let service = ShopService::new(repository);

    tauri::Builder::default()
        .manage(service)
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::login,
            commands::restore_session,
            commands::logout,
            commands::bootstrap_demo,
            commands::get_storefront,
            commands::get_cart,
            commands::add_to_cart,
            commands::update_cart_item,
            commands::checkout,
            commands::get_orders,
            commands::get_order_detail,
            commands::get_admin_dashboard,
            commands::get_product_sales_by_day,
            commands::update_order_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
