use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("home_sections", |table| {
            table.id();
            table.text("kind");
            table.text("title").nullable();
            table.text("eyebrow").nullable();
            table.integer("position").default(0);
            table.boolean("is_active").default(false);
            table.text("product_source").nullable();
            table.text("category").nullable();
            table.text("product_ids").nullable();
            table.integer("limit").nullable();
            table.text("text").nullable();
            table.text("cta_label").nullable();
            table.text("cta_url").nullable();
            table.timestamps();
        })
        .await
}
