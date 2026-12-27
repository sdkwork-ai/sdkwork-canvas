#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const baseline = readFileSync(path.join(ROOT, 'database/ddl/baseline/postgres/0001_canvas_baseline.sql'), 'utf8');
const up = readFileSync(path.join(ROOT, 'database/migrations/postgres/0002_canvas_reference_indexes.up.sql'), 'utf8');
const down = readFileSync(path.join(ROOT, 'database/migrations/postgres/0002_canvas_reference_indexes.down.sql'), 'utf8');
const expected = ["idx_canvas_page_workspace_id","idx_canvas_page_parent_page_id","idx_canvas_page_search_projection_page_id","idx_canvas_ai_job_workspace_id","idx_canvas_ai_job_source_job_id","idx_canvas_ai_suggestion_workspace_id","idx_canvas_ai_suggestion_page_id","idx_canvas_ai_suggestion_ai_job_id","idx_canvas_ai_feedback_workspace_id","idx_canvas_ai_feedback_job_id","idx_canvas_ai_feedback_suggestion_id"];
for (const name of expected) {
  assert.ok(name.length <= 63, `index name too long: ${name}`);
  assert.ok(baseline.includes(`CREATE INDEX IF NOT EXISTS ${name}`), `baseline missing ${name}`);
  assert.ok(up.includes(`CREATE INDEX CONCURRENTLY IF NOT EXISTS ${name}`), `up missing ${name}`);
  assert.ok(down.includes(`DROP INDEX CONCURRENTLY IF EXISTS ${name}`), `down missing ${name}`);
}
process.stdout.write('0002_canvas_reference_indexes-indexes.contract.test.mjs passed (' + expected.length + ' indexes)\n');
