use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .nullable()
                .constrained()
                .null_on_delete();
            table.string("number").unique();
            table.string("email");
            table.string("name");
            table.string("phone");
            table.string("address_line");
            table.string("city");
            table.string("zone");
            table.string("postal_code").nullable();
            table.string("delivery_method");
            table.big_integer("subtotal_paisa");
            table.big_integer("shipping_paisa");
            table.big_integer("total_paisa");
            table.string("currency").default("NPR");
            table.string("payment_method");
            table.string("status").default("pending");
            table.string("gateway_ref").nullable();
            table.string("gateway_txn_id").nullable();
            table.timestamp("paid_at").nullable();
            table.timestamps();

            table.index("gateway_ref");
            table.index(["status", "created_at"]);
        })
        .await
}
