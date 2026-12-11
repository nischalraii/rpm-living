use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("nav_items", |table| {
            table.id();
            table.text("label");
            table.text("url");
            table.text("audience").default("all");
            table.integer("position").default(0);
            table.boolean("is_active").default(false);
            table.timestamps();
        })
        .await
}
