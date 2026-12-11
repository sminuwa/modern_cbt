use laravel::db::AnyTransaction;

/// Phase 12 — centre sync inbound events + package acknowledgements.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("centre_sync_inbound_events", |table| {
            table.uuid("event_id").primary();
            table.uuid("centre_id").index();
            table.uuid("server_id").nullable().index();
            table.string("entity_type").length(64);
            table.jsonb("payload");
            table.timestamps();
            table.index(["centre_id", "created_at"]);
        })
        .await?;

    tx.schema()
        .create("centre_package_acknowledgements", |table| {
            table.uuid("id").primary();
            table.uuid("package_id").index();
            table.uuid("centre_id").index();
            table.uuid("server_id").nullable().index();
            table.string("content_sha256").length(128).nullable();
            table.boolean("verified").default(false);
            table.timestamps();
            table.unique(["package_id", "centre_id"]);
        })
        .await
}
