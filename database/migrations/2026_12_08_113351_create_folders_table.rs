use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("folders", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("parent_id")
                .nullable()
                .references("folders")
                .restrict_on_delete();
            table.string("name");
            table.small_integer("depth");
            table.string("path").length(1024);
            table.integer("position").default(0);
            table.timestamps();

            table.index("parent_id");
            table.index("path");
            table.check("folders_depth_check", col("depth").between(0, 4));
        })
        .await?;

    tx.schema()
        .create("folder_grants", |table| {
            table.id();
            table.foreign_uuid("folder_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("level");
            table.timestamps();

            table.unique(["folder_id", "user_id"]);
            table.index("user_id");
        })
        .await
}
