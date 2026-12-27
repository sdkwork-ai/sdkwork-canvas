-- sdkwork:migration
-- id: 0002_canvas_reference_indexes
-- engine: postgres
-- module: canvas
-- purpose: Add leading supporting indexes for reference/foreign-key columns
--   and tenant-leading indexes for tenant-scoped tables without one
--   (DATABASE_SPEC.md sections 10.1 and 10.2, DB180).
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (concurrent builds; does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min
--
-- Run each statement outside a transaction (CREATE INDEX CONCURRENTLY is
-- rejected inside one). An interrupted build may leave an invalid index; drop
-- that exact invalid index and rerun.

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_canvas_page_workspace_id
    ON canvas_page (workspace_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_canvas_page_parent_page_id
    ON canvas_page (parent_page_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_canvas_page_search_projection_page_id
    ON canvas_page_search_projection (page_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_canvas_ai_job_workspace_id
    ON canvas_ai_job (workspace_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_canvas_ai_job_source_job_id
    ON canvas_ai_job_source (job_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_canvas_ai_suggestion_workspace_id
    ON canvas_ai_suggestion (workspace_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_canvas_ai_suggestion_page_id
    ON canvas_ai_suggestion (page_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_canvas_ai_suggestion_ai_job_id
    ON canvas_ai_suggestion (ai_job_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_canvas_ai_feedback_workspace_id
    ON canvas_ai_feedback (workspace_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_canvas_ai_feedback_job_id
    ON canvas_ai_feedback (job_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_canvas_ai_feedback_suggestion_id
    ON canvas_ai_feedback (suggestion_id);
