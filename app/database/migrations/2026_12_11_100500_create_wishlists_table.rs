use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wishlists", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .constrained()
                .cascade_on_delete();
            table
                .foreign_id("product_id")
                .constrained()
                .cascade_on_delete();
            table.timestamps();

            table.unique(["user_id", "product_id"]);
        })
        .await
}
