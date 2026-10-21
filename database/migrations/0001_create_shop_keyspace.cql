CREATE KEYSPACE IF NOT EXISTS shop
WITH replication = {
    'class': 'SimpleStrategy',
    'replication_factor': 1
}
AND durable_writes = true;
