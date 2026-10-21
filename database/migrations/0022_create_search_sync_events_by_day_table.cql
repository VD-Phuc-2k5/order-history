CREATE TABLE IF NOT EXISTS shop.search_sync_events_by_day (
    event_date DATE,
    event_id TIMEUUID,
    entity_type TEXT,
    entity_id UUID,
    operation TEXT,
    payload TEXT,
    created_at TIMESTAMP,
    processed_at TIMESTAMP,
    status TEXT,
    retry_count INT,
    PRIMARY KEY ((event_date), event_id)
) WITH CLUSTERING ORDER BY (event_id ASC);
