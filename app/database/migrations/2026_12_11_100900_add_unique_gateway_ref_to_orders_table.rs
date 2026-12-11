use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("orders", |table| {
            // Multiple unpaid orders may have no reference; SQLite allows
            // repeated NULLs in a unique index.
            table.unique("gateway_ref");
        })
        .await
}
