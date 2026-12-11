use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payment_methods", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .constrained()
                .cascade_on_delete();
            table.string("kind");
            table.string("label");
            table.string("masked_ref").nullable();
            table.boolean("is_default").default(false);
            table.timestamps();
        })
        .await
}
