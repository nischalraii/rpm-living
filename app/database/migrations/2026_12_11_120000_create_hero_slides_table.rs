use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("hero_slides", |table| {
            table.id();
            table.text("image_path");
            table.text("eyebrow").nullable();
            table.text("title");
            table.text("subtitle").nullable();
            table.text("cta_label").nullable();
            table.text("cta_url").nullable();
            table.integer("position").default(0);
            table.boolean("is_active").default(false);
            table.timestamps();
        })
        .await
}
