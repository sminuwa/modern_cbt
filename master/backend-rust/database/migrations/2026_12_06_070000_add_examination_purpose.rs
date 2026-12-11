use laravel::db::AnyTransaction;

/// Examination purpose drives whether session/semester are required.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("examinations", |table| {
            table.string("purpose").length(32).default("academic");
        })
        .await?;

    Ok(())
}
