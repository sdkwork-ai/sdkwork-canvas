# sdkwork-canvas-app-sdk

SDKWork Canvas App API SDK family metadata skeleton.

This directory declares the owner-authored SDK family contract for the app/client surface generated from `../../apis/app-api/canvas/canvas-app-api.openapi.json`.

Status:

- Authority: `sdkwork-canvas-app-api`
- SDK family: `sdkwork-canvas-app-sdk`
- API prefix: `/app/v3/api`
- Standard profile: `sdkwork-v3`
- Generated output: not created in this phase

Dependencies:

- `sdkwork-iam-app-sdk` for appbase IAM/session capabilities.
- `sdkwork-drive-app-sdk` for Drive-backed content, folders, assets, uploader, and version facades.

Rules:

- Notes does not copy Drive OpenAPI operations into this SDK family.
- Generated Drive transports are dependency-owned and must not be imported or forked by Notes generated output.
- Frontend services should receive Notes and Drive SDK clients through injected ports rather than raw HTTP.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=9c94d9c8ceff5a81334f0beaa1f72ae197b128d1e21607b711e5f3770f7a890b template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Canvas App API SDK |
| SDK family | `sdkwork-canvas-app-sdk` |
| SDK owner | `sdkwork-canvas` |
| API authority | `sdkwork-canvas-app-api` |
| Surface | `app-api` |
| API prefix | `/app/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `SdkworkNotesAppClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `canvas.workspaces` | `list` | `GET /app/v3/api/canvas/workspaces` | dual-token | `canvas.workspaces.list` | List Notes workspaces visible to the current app principal. |
| `canvas.workspaces` | `create` | `POST /app/v3/api/canvas/workspaces` | dual-token | `canvas.workspaces.create` | Create a Notes workspace and bind it to a Drive Notes space or compatible app-upload space. |
| `canvas.workspaces.bootstrap` | `retrieve` | `GET /app/v3/api/canvas/workspaces/{workspaceId}/bootstrap` | dual-token | `canvas.workspaces.bootstrap.retrieve` | Retrieve workspace bootstrap metadata for editor startup. |
| `canvas.pages` | `list` | `GET /app/v3/api/canvas/workspaces/{workspaceId}/boards` | dual-token | `canvas.pages.list` | List pages in a workspace. |
| `canvas.pages` | `create` | `POST /app/v3/api/canvas/workspaces/{workspaceId}/boards` | dual-token | `canvas.pages.create` | Create a Drive-backed Notes page. |
| `canvas.pages` | `retrieve` | `GET /app/v3/api/canvas/boards/{pageId}` | dual-token | `canvas.pages.retrieve` | Retrieve Notes page metadata and Drive binding references. |
| `canvas.pages` | `update` | `PATCH /app/v3/api/canvas/boards/{pageId}` | dual-token | `canvas.pages.update` | Update mutable Notes page metadata. |
| `canvas.pages` | `remoteApply` | `POST /app/v3/api/canvas/boards/{pageId}/remote_apply` | dual-token | `canvas.pages.remoteApply` | Apply a queued sync mutation to a Notes page. |
| `canvas.pages.content` | `retrieve` | `GET /app/v3/api/canvas/boards/{pageId}/content` | dual-token | `canvas.pages.content.retrieve` | Retrieve Drive-backed page content through the Notes facade. |
| `canvas.pages.content` | `update` | `PUT /app/v3/api/canvas/boards/{pageId}/content` | dual-token | `canvas.pages.content.update` | Update Drive-backed page content and refresh Notes current version pointers. |
| `canvas.pages.versions` | `list` | `GET /app/v3/api/canvas/boards/{pageId}/versions` | dual-token | `canvas.pages.versions.list` | List Drive node versions for a Notes page through the Notes business facade. |
| `canvas.search` | `list` | `GET /app/v3/api/canvas/search` | dual-token | `canvas.search.list` | Search Notes page projections while preserving Drive version provenance. |
| `canvas.aiJobs` | `create` | `POST /app/v3/api/canvas/ai_jobs` | dual-token | `canvas.aiJobs.create` | Create an auditable AI job for selected pages, collections, or workspace context. |
| `canvas.pages.aiSuggestions` | `list` | `GET /app/v3/api/canvas/boards/{pageId}/ai_suggestions` | dual-token | `canvas.pages.aiSuggestions.list` | List reviewable AI suggestions for a Notes page. |
| `canvas.aiSuggestions` | `accept` | `POST /app/v3/api/canvas/ai_suggestions/{aiSuggestionId}/accept` | dual-token | `canvas.aiSuggestions.accept` | Accept a reviewable AI suggestion for a Notes page. |
| `canvas.aiSuggestions` | `reject` | `POST /app/v3/api/canvas/ai_suggestions/{aiSuggestionId}/reject` | dual-token | `canvas.aiSuggestions.reject` | Reject a reviewable AI suggestion for a Notes page. |
| `canvas.aiSuggestions` | `apply` | `POST /app/v3/api/canvas/ai_suggestions/{aiSuggestionId}/apply` | dual-token | `canvas.aiSuggestions.apply` | Apply an accepted AI suggestion to Drive-backed page content. |
| `canvas.aiSuggestions.feedback` | `create` | `POST /app/v3/api/canvas/ai_suggestions/{aiSuggestionId}/feedback` | dual-token | `canvas.aiSuggestions.feedback.create` | Record user feedback for an AI suggestion quality loop. |
| `canvas.pages.versions` | `restore` | `POST /app/v3/api/canvas/boards/{pageId}/versions/{driveVersionId}/restore` | dual-token | `canvas.pages.versions.restore` | Restore a Drive-owned page content version through the Notes business facade. |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/canvas-app-sdk` | `npm install @sdkwork/canvas-app-sdk` | `sdkwork-canvas-app-sdk-typescript` | materialized |
| Python | `sdkwork-canvas-app-sdk` | `pip install sdkwork-canvas-app-sdk` | `sdkwork-canvas-app-sdk-python` | declared |
| Go | `github.com/sdkwork/sdkwork-canvas-app-sdk` | `go get github.com/sdkwork/sdkwork-canvas-app-sdk` | `sdkwork-canvas-app-sdk-go` | declared |
| Java | `com.sdkwork:sdkwork-canvas-app-sdk` | `mvn dependency:get -Dartifact=com.sdkwork:sdkwork-canvas-app-sdk:LATEST` | `sdkwork-canvas-app-sdk-java` | declared |
| Rust | `sdkwork-canvas-app-sdk` | `cargo add sdkwork-canvas-app-sdk` | `sdkwork-canvas-app-sdk-rust` | declared |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-app-sdk` | appbase-identity-and-session-capability | `sdkwork-iam-app-api` | `/app/v3/api` | go: github.com/sdkwork/sdkwork-iam-app-sdk; java: com.sdkwork:sdkwork-iam-app-sdk; python: sdkwork-iam-app-sdk; rust: sdkwork-iam-app-sdk; typescript: @sdkwo... |
| `sdkwork-drive-app-sdk` | drive-app-file-capability | `sdkwork-drive.app` | `/app/v3/api` | go: github.com/sdkwork/sdkwork-drive-app-sdk; java: com.sdkwork:sdkwork-drive-app-sdk; python: sdkwork-drive-app-sdk; rust: sdkwork-drive-app-sdk; typescript... |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [canvas-app-sdk-integration/SKILL.md](skills/canvas-app-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-canvas-app-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
