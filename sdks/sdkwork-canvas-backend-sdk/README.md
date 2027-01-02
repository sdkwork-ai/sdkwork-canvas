# sdkwork-canvas-backend-sdk

SDKWork Canvas Backend API SDK family metadata skeleton.

This directory declares the backend-admin SDK family generated from `../../apis/backend-api/canvas/canvas-backend-api.openapi.json`.

Status:

- Authority: `sdkwork-canvas-backend-api`
- SDK family: `sdkwork-canvas-backend-sdk`
- API prefix: `/backend/v3/api`
- Standard profile: `sdkwork-v3`
- Generated output: not created in this phase

Dependencies:

- `sdkwork-iam-backend-sdk` for backend-admin context and appbase management capabilities.
- `sdkwork-drive-backend-sdk` for Drive file governance, diagnostics, version retention, quota, provider, and repair capabilities.

Rules:

- Notes backend APIs may diagnose or repair Notes metadata bindings, but Drive storage/provider/version lifecycle remains Drive-owned.
- Notes backend SDK generation must not copy Drive backend operations into Notes generated transports.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=3e3f1d2eccc4ff4a71570faa6423124543ba26b0d7b2852f717fc273ac5e99a2 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Canvas Backend API SDK |
| SDK family | `sdkwork-canvas-backend-sdk` |
| SDK owner | `sdkwork-canvas` |
| API authority | `sdkwork-canvas-backend-api` |
| Surface | `backend-api` |
| API prefix | `/backend/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `SdkworkNotesBackendClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `canvas.workspaces.admin` | `list` | `GET /backend/v3/api/canvas/workspaces` | dual-token | `canvas.workspaces.admin.list` | List Notes workspaces for backend-admin governance. |
| `canvas.workspaces.admin` | `retrieve` | `GET /backend/v3/api/canvas/workspaces/{workspaceId}` | dual-token | `canvas.workspaces.admin.retrieve` | Retrieve backend-admin workspace diagnostics. |
| `canvas.workspaces.admin` | `update` | `PATCH /backend/v3/api/canvas/workspaces/{workspaceId}` | dual-token | `canvas.workspaces.admin.update` | Update backend-admin workspace governance fields. |
| `canvas.workspaces.projection` | `rebuild` | `POST /backend/v3/api/canvas/workspaces/{workspaceId}/projection_rebuild` | dual-token | `canvas.workspaces.projection.rebuild` | Queue a projection rebuild for a Notes workspace. |
| `canvas.indexJobs` | `list` | `GET /backend/v3/api/canvas/index_jobs` | dual-token | `canvas.indexJobs.list` | List Notes index and projection jobs. |
| `canvas.indexJobs` | `create` | `POST /backend/v3/api/canvas/index_jobs` | dual-token | `canvas.indexJobs.create` | Create an index or projection job. |
| `canvas.indexJobs` | `retrieve` | `GET /backend/v3/api/canvas/index_jobs/{indexJobId}` | dual-token | `canvas.indexJobs.retrieve` | Retrieve an index or projection job. |
| `canvas.aiJobs.admin` | `list` | `GET /backend/v3/api/canvas/ai_jobs` | dual-token | `canvas.aiJobs.admin.list` | List AI jobs for backend-admin review. |
| `canvas.aiJobs.admin` | `retrieve` | `GET /backend/v3/api/canvas/ai_jobs/{aiJobId}` | dual-token | `canvas.aiJobs.admin.retrieve` | Retrieve backend-admin AI job details. |
| `canvas.aiJobs` | `cancel` | `POST /backend/v3/api/canvas/ai_jobs/{aiJobId}/cancel` | dual-token | `canvas.aiJobs.cancel` | Cancel a running AI job through backend-admin controls. |
| `canvas.diagnostics.driveOrphans` | `list` | `GET /backend/v3/api/canvas/diagnostics/drive_orphans` | dual-token | `canvas.diagnostics.driveOrphans.list` | List Notes metadata records with missing or inconsistent Drive bindings. |
| `canvas.diagnostics.driveOrphans` | `create` | `POST /backend/v3/api/canvas/diagnostics/drive_orphans` | dual-token | `canvas.diagnostics.driveOrphans.create` | Queue repair for Notes metadata records with inconsistent Drive bindings. |
| `canvas.aiJobs` | `claim` | `POST /backend/v3/api/canvas/ai_jobs/{aiJobId}/claim` | dual-token | `canvas.aiJobs.claim` | Claim a queued AI job for backend worker execution. |
| `canvas.aiJobs` | `complete` | `POST /backend/v3/api/canvas/ai_jobs/{aiJobId}/complete` | dual-token | `canvas.aiJobs.complete` | Complete a running AI job and persist reviewable suggestions. |
| `canvas.aiSuggestions` | `accept` | `POST /backend/v3/api/canvas/ai_suggestions/{aiSuggestionId}/accept` | dual-token | `canvas.aiSuggestions.accept` | Accept an AI suggestion through backend-admin controls. |
| `canvas.aiSuggestions` | `reject` | `POST /backend/v3/api/canvas/ai_suggestions/{aiSuggestionId}/reject` | dual-token | `canvas.aiSuggestions.reject` | Reject an AI suggestion through backend-admin controls. |
| `canvas.aiSuggestions` | `apply` | `POST /backend/v3/api/canvas/ai_suggestions/{aiSuggestionId}/apply` | dual-token | `canvas.aiSuggestions.apply` | Apply an accepted AI suggestion through backend-admin controls. |
| `canvas.aiSuggestions.feedback` | `list` | `GET /backend/v3/api/canvas/ai_suggestions/{aiSuggestionId}/feedback` | dual-token | `canvas.aiSuggestions.feedback.list` | List AI suggestion feedback for backend-admin quality review. |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/canvas-backend-sdk` | `npm install @sdkwork/canvas-backend-sdk` | `sdkwork-canvas-backend-sdk-typescript` | materialized |
| Python | `sdkwork-canvas-backend-sdk` | `pip install sdkwork-canvas-backend-sdk` | `sdkwork-canvas-backend-sdk-python` | declared |
| Go | `github.com/sdkwork/sdkwork-canvas-backend-sdk` | `go get github.com/sdkwork/sdkwork-canvas-backend-sdk` | `sdkwork-canvas-backend-sdk-go` | declared |
| Java | `com.sdkwork:sdkwork-canvas-backend-sdk` | `mvn dependency:get -Dartifact=com.sdkwork:sdkwork-canvas-backend-sdk:LATEST` | `sdkwork-canvas-backend-sdk-java` | declared |
| Rust | `sdkwork-canvas-backend-sdk` | `cargo add sdkwork-canvas-backend-sdk` | `sdkwork-canvas-backend-sdk-rust` | declared |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-backend-sdk` | appbase-backend-management-capability | `sdkwork-iam-backend-api` | `/backend/v3/api` | go: github.com/sdkwork/sdkwork-iam-backend-sdk; java: com.sdkwork:sdkwork-iam-backend-sdk; python: sdkwork-iam-backend-sdk; rust: sdkwork-iam-backend-sdk; ty... |
| `sdkwork-drive-backend-sdk` | drive-backend-file-governance-capability | `sdkwork-drive.backend` | `/backend/v3/api` | go: github.com/sdkwork/sdkwork-drive-backend-sdk; java: com.sdkwork:sdkwork-drive-backend-sdk; python: sdkwork-drive-backend-sdk; rust: sdkwork-drive-backend... |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [canvas-backend-sdk-integration/SKILL.md](skills/canvas-backend-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-canvas-backend-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
