use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_variants", |table| {
            table.id();
            table
                .foreign_id("product_id")
                .constrained()
                .cascade_on_delete();
            table.string("size");
            table.integer("stock").default(0);

            table.unique(["product_id", "size"]);
        })
        .await
}
