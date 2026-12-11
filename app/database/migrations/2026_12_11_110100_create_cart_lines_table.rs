use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("cart_lines", |table| {
            table.id();
            table
                .foreign_id("cart_id")
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("product_id")
                .constrained()
                .cascade_on_delete();
            // `constrained()` would infer "variants"; the table is product_variants.
            table
                .foreign_id("variant_id")
                .nullable()
                .references("product_variants")
                .null_on_delete();
            table.integer("quantity");
            table.timestamps();
        })
        .await
}
