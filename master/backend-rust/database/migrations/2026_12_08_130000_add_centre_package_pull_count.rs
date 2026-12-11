use laravel::db::AnyTransaction;

/// Count how many times a centre pulled/acknowledged a package.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("centre_package_acknowledgements", |table| {
            table.integer("pull_count").unsigned().default(1);
        })
        .await?;

    Ok(())
}
