use laravel::db::AnyTransaction;

/// M5 examination centres + servers (Phase 09 / PHP `2026_12_05_230000` parity).
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("examination_centres", |table| {
            table.uuid("id").primary();
            table.string("code").length(64).unique();
            table.string("name");
            table.string("type").length(32).default("college_owned");
            table.uuid("owner_college_id").nullable().index();
            table.big_integer("admin_user_id").nullable().index();
            table.string("city").nullable();
            table.string("country").length(8).nullable();
            table.string("address").nullable();
            table.integer("capacity").unsigned().default(0);
            table.string("status").length(32).default("pending");
            table.string("sync_status").length(32).default("unknown");
            table.timestamp("last_seen_at").nullable();
            table.timestamp("approved_at").nullable();
            table.timestamp("activated_at").nullable();
            table.jsonb("meta").nullable();
            table.timestamps();
            table.index(["type", "status"]);
            table.index(["owner_college_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("centre_college", |table| {
            table.uuid("id").primary();
            table.uuid("centre_id").index();
            table.uuid("college_id").index();
            table.string("status").length(32).default("authorized");
            table.big_integer("authorized_by").nullable().index();
            table.timestamp("authorized_at").nullable();
            table.text("notes").nullable();
            table.timestamps();
            table.unique(["centre_id", "college_id"]);
        })
        .await?;

    tx.schema()
        .create("centre_servers", |table| {
            table.uuid("id").primary();
            table.uuid("centre_id").index();
            table.string("server_code").length(64);
            table.string("hostname").nullable();
            table.string("device_identity").nullable();
            table.string("software_version").length(64).nullable();
            table.string("client_id").length(64).unique();
            table.string("client_secret_hash");
            table.string("status").length(32).default("pending");
            table.timestamp("activated_at").nullable();
            table.timestamp("revoked_at").nullable();
            table.timestamp("last_heartbeat_at").nullable();
            table.jsonb("meta").nullable();
            table.timestamps();
            table.unique(["centre_id", "server_code"]);
            table.index(["centre_id", "status"]);
        })
        .await?;

    tx.schema()
        .create("centre_status_events", |table| {
            table.uuid("id").primary();
            table.uuid("centre_id").index();
            table.uuid("server_id").nullable().index();
            table.big_integer("actor_user_id").nullable().index();
            table.string("action").length(64);
            table.string("from_status").length(32).nullable();
            table.string("to_status").length(32).nullable();
            table.text("notes").nullable();
            table.jsonb("meta").nullable();
            table.timestamps();
            table.index(["centre_id", "created_at"]);
        })
        .await
}
