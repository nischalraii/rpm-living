use laravel::db::Transaction;

/// Databases created before the order_items migration was corrected carry a
/// `variant_id` foreign key referencing a nonexistent `variants` table, so
/// inserting a sized order item fails with "no such table: main.variants".
/// Fresh databases already build the correct key; this repair is a no-op
/// there (drop + re-add the same constraint) and fixes existing ones.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("order_items", |table| {
            table.drop_foreign(["variant_id"]);
            table
                .foreign_id("variant_id")
                .nullable()
                .change()
                .references("product_variants")
                .null_on_delete();
        })
        .await
}
