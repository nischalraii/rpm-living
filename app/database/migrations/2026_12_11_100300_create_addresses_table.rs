use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("addresses", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .constrained()
                .cascade_on_delete();
            table.string("label");
            table.string("recipient");
            table.string("phone");
            table.string("address_line");
            table.string("city");
            table.string("zone");
            table.string("postal_code").nullable();
            table.boolean("is_default").default(false);
            table.timestamps();

            table.index(["user_id", "is_default"]);
        })
        .await
}
