-- sdkwork:migration
-- id: 0002_canvas_reference_indexes
-- engine: postgres
-- module: canvas
-- purpose: Revert the reference/tenant supporting indexes.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_canvas_page_workspace_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_canvas_page_parent_page_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_canvas_page_search_projection_page_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_canvas_ai_job_workspace_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_canvas_ai_job_source_job_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_canvas_ai_suggestion_workspace_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_canvas_ai_suggestion_page_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_canvas_ai_suggestion_ai_job_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_canvas_ai_feedback_workspace_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_canvas_ai_feedback_job_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_canvas_ai_feedback_suggestion_id;
