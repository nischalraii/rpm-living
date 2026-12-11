use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("order_items", |table| {
            table.id();
            table.foreign_id("order_id").constrained().cascade_on_delete();
            table
                .foreign_id("product_id")
                .nullable()
                .constrained()
                .null_on_delete();
            // `constrained()` would infer "variants"; the table is product_variants.
            table
                .foreign_id("variant_id")
                .nullable()
                .references("product_variants")
                .null_on_delete();
            table.string("product_name");
            table.string("variant_label").nullable();
            table.big_integer("unit_price_paisa");
            table.integer("quantity");
        })
        .await
}
