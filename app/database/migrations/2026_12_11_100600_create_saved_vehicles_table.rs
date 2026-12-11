use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("saved_vehicles", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .constrained()
                .cascade_on_delete();
            table.string("make_model");
            table.integer("year").nullable();
            table.text("notes").nullable();
            table.timestamps();
        })
        .await
}
