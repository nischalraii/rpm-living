use app::models::{DeliveryMethod, Product, ProductVariant, Size};
use app::orders::totals::{OrderLine, line_total_paisa, subtotal_paisa, totals};
use laravel::model::create;
use laravel::testing::prelude::*;

const STANDARD_PAISA: i64 = 25_000;
const EXPRESS_PAISA: i64 = 270_000;
const FREE_THRESHOLD_PAISA: i64 = 5_000_000;

#[laravel::test]
async fn a_line_totals_in_paisa(_app: Application) {
    assert_eq!(line_total_paisa(4_850_000, 2), 9_700_000);
    assert_eq!(line_total_paisa(1_250_000, 0), 0);
}

#[laravel::test]
async fn the_total_is_subtotal_plus_shipping(_app: Application) {
    let lines = [
        OrderLine {
            unit_price_paisa: 4_850_000,
            quantity: 1,
        },
        OrderLine {
            unit_price_paisa: 1_250_000,
            quantity: 2,
        },
    ];

    let result = totals(&lines, DeliveryMethod::Standard);

    assert_eq!(subtotal_paisa(&lines), 7_350_000);
    assert_eq!(result.subtotal_paisa, 7_350_000);
    assert_eq!(result.shipping_paisa, 0, "NPR 73,500 clears the threshold");
    assert_eq!(result.total_paisa, result.subtotal_paisa + result.shipping_paisa);
}

#[laravel::test]
async fn standard_delivery_is_free_only_at_the_threshold(_app: Application) {
    let just_below = [OrderLine {
        unit_price_paisa: FREE_THRESHOLD_PAISA - 1,
        quantity: 1,
    }];
    let at_threshold = [OrderLine {
        unit_price_paisa: FREE_THRESHOLD_PAISA,
        quantity: 1,
    }];

    assert_eq!(
        totals(&just_below, DeliveryMethod::Standard).shipping_paisa,
        STANDARD_PAISA
    );
    assert_eq!(totals(&at_threshold, DeliveryMethod::Standard).shipping_paisa, 0);
}

#[laravel::test]
async fn express_keeps_its_rate_above_the_threshold(_app: Application) {
    let lines = [OrderLine {
        unit_price_paisa: 11_500_000,
        quantity: 1,
    }];

    let result = totals(&lines, DeliveryMethod::Express);

    assert_eq!(result.shipping_paisa, EXPRESS_PAISA);
    assert_eq!(result.total_paisa, 11_500_000 + EXPRESS_PAISA);
}

#[laravel::test]
async fn a_product_sells_each_size_once(_app: Application) -> laravel::Result<()> {
    let product = Product::factory().create().await?;

    create!(ProductVariant {
        product_id: product.id,
        size: Size::M,
        stock: 3,
    })
    .await?;

    let duplicate = create!(ProductVariant {
        product_id: product.id,
        size: Size::M,
        stock: 3,
    })
    .await;

    assert!(duplicate.is_err(), "the unique (product_id, size) index must hold");
    assert_eq!(product.variants().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_seeded_catalogue_prices_in_integer_paisa(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::database).await;

    let active = Product::query().filter(Product::is_active.eq(true)).count().await?;
    assert_eq!(active, 8, "the eight catalogue products are active");

    let helmet = Product::query()
        .filter(Product::slug.eq("apex-carbon"))
        .first_or_fail()
        .await?;
    assert_eq!(helmet.price_paisa, 4_850_000);
    assert_eq!(helmet.variants().count().await?, 4, "S, M, L and XL");

    let inactive = Product::query().filter(Product::is_active.eq(false)).count().await?;
    assert_eq!(inactive, 2);

    Ok(())
}
