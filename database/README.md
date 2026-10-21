# Cassandra migrations

The baseline schema is split into one migration per table. `migrations/migrate.cql`
is the ordered entry point used by the local Cassandra container.

## Run all migrations

Start or recreate the Cassandra container so the read-only migration mount is present:

```powershell
docker compose up -d --force-recreate cassandra
docker compose exec cassandra cqlsh -f /migrations/migrate.cql
```

The baseline uses `IF NOT EXISTS`, so it is safe to run again. This does not update an
existing table whose definition has changed.

## Run one migration

Each table file uses a fully qualified table name and can be executed independently after
the `shop` keyspace exists:

```powershell
docker compose exec cassandra cqlsh -f /migrations/0015_create_orders_by_user_table.cql
```

## Verify

```powershell
docker compose exec cassandra cqlsh -e "DESCRIBE KEYSPACE shop"
```

## Adding schema changes

- Never edit an already-applied migration to change a live database.
- Append the next numbered migration, for example `0023_add_order_channel.cql`.
- Add a `SOURCE` line for it at the end of `migrations/migrate.cql`.
- Prefer additive changes. Cassandra does not support general foreign keys or transactional
  rollbacks across schema/data changes.
- The application must keep denormalized query tables synchronized.
