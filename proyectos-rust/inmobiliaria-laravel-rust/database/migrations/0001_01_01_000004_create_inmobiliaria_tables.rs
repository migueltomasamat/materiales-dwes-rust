use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("role").default("agente");
            table.string("api_token").length(64).nullable().unique();
        })
        .await?;

    tx.schema()
        .create("provincias", |table| {
            table.id();
            table.string("nombre").unique();
            table.string("codigo_ine").length(2).unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("ciudades", |table| {
            table.id();
            table
                .foreign_id("provincia_id")
                .references("provincias")
                .cascade_on_delete();
            table.string("nombre");
            table.string("codigo_postal").length(5);
            table.timestamps();

            table.index(["provincia_id", "nombre"]);
        })
        .await?;

    tx.schema()
        .create("inmuebles", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table
                .foreign_id("ciudad_id")
                .references("ciudades")
                .cascade_on_delete();
            table.string("referencia_catastral").length(20).unique();
            table.string("titulo");
            table.text("descripcion").nullable();
            table.string("tipo").default("piso");
            table.string("operacion").default("venta");
            table.big_integer("precio");
            table.integer("metros_cuadrados");
            table.integer("habitaciones").default(2);
            table.boolean("disponible").default(true);
            table.timestamps();

            table.index(["ciudad_id", "operacion", "precio"]);
        })
        .await?;

    tx.schema()
        .create("perfiles", |table| {
            table.id();
            table
                .foreign_id("inmueble_id")
                .unique()
                .references("inmuebles")
                .cascade_on_delete();
            table.string("certificado_energetico").length(2).default("C");
            table.string("orientacion").default("sur");
            table.boolean("garaje").default(false);
            table.boolean("ascensor").default(true);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("ofertas", |table| {
            table.id();
            table
                .foreign_id("inmueble_id")
                .references("inmuebles")
                .cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.big_integer("importe");
            table.string("estado").default("pendiente");
            table.text("comentario").nullable();
            table.timestamps();

            table.index(["inmueble_id", "estado"]);
        })
        .await
}
