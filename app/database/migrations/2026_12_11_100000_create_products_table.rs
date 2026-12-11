use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.id();
            table.string("name").length(120);
            table.string("slug").unique();
            table.string("category");
            table.text("description");
            table.big_integer("price_paisa");
            table.integer("stock").default(0);
            table.string("colorway").nullable();
            table.boolean("is_active").default(true);
            table.string("featured_image_path");
            table.timestamps();

            table.index(["category", "is_active"]);
        })
        .await
}
