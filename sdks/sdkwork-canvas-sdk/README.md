# sdkwork-canvas-sdk

SDKWork Canvas Open API SDK family metadata skeleton.

This directory declares the public/domain integration SDK family generated from `../../apis/open-api/canvas/canvas-open-api.openapi.json`.

Status:

- Authority: `sdkwork-canvas-open-api`
- SDK family: `sdkwork-canvas-sdk`
- API prefix: `/canvas/v3/api`
- Standard profile: `sdkwork-v3`
- Generated output: not created in this phase

Dependency boundary:

- This Open API SDK uses API key context only.
- It does not depend on appbase login/session SDKs.
- It does not copy Drive API operations or expose Drive storage/provider internals.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=a3630beb8c679c7eae4e23a1287e124ecc1825b038d53880da42fbd38cfd450f template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Canvas Open API SDK |
| SDK family | `sdkwork-canvas-sdk` |
| SDK owner | `sdkwork-canvas` |
| API authority | `sdkwork-canvas-open-api` |
| Surface | `open-api` |
| API prefix | `/canvas/v3/api` |
| Protocol | `http-openapi` |
| Auth | api-key |
| Primary client | `SdkworkNotesOpenClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `canvas.workspaces` | `list` | `GET /canvas/v3/api/workspaces` | api-key | `canvas.workspaces.list` | List workspaces available to the API key context. |
| `canvas.pages` | `list` | `GET /canvas/v3/api/pages` | api-key | `canvas.pages.list` | List pages available to the API key context. |
| `canvas.pages` | `create` | `POST /canvas/v3/api/pages` | api-key | `canvas.pages.create` | Create a Drive-backed page through Open API. |
| `canvas.pages` | `retrieve` | `GET /canvas/v3/api/boards/{pageId}` | api-key | `canvas.pages.retrieve` | Retrieve page metadata through Open API. |
| `canvas.pages` | `update` | `PATCH /canvas/v3/api/boards/{pageId}` | api-key | `canvas.pages.update` | Update page metadata through Open API. |
| `canvas.pages.content` | `retrieve` | `GET /canvas/v3/api/boards/{pageId}/content` | api-key | `canvas.pages.content.retrieve` | Retrieve Drive-backed page content through the Notes Open API facade. |
| `canvas.pages.content` | `update` | `PUT /canvas/v3/api/boards/{pageId}/content` | api-key | `canvas.pages.content.update` | Update Drive-backed page content through Open API. |
| `canvas.pages.versions` | `list` | `GET /canvas/v3/api/boards/{pageId}/versions` | api-key | `canvas.pages.versions.list` | List Drive node versions for a Notes page. |
| `canvas.search` | `list` | `GET /canvas/v3/api/search` | api-key | `canvas.search.list` | Search page projections through Open API. |
| `canvas.exports` | `create` | `POST /canvas/v3/api/exports` | api-key | `canvas.exports.create` | Create an export job for pages, collections, or a workspace. |
| `canvas.exports` | `retrieve` | `GET /canvas/v3/api/exports/{exportId}` | api-key | `canvas.exports.retrieve` | Retrieve export job status. |
| `canvas.pages.versions` | `restore` | `POST /canvas/v3/api/boards/{pageId}/versions/{driveVersionId}/restore` | api-key | `canvas.pages.versions.restore` | Restore a Drive-owned page content version through Open API. |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/canvas-sdk` | `npm install @sdkwork/canvas-sdk` | `sdkwork-canvas-sdk-typescript` | materialized |
| Python | `sdkwork-canvas-sdk` | `pip install sdkwork-canvas-sdk` | `sdkwork-canvas-sdk-python` | declared |
| Go | `github.com/sdkwork/sdkwork-canvas-sdk` | `go get github.com/sdkwork/sdkwork-canvas-sdk` | `sdkwork-canvas-sdk-go` | declared |
| Java | `com.sdkwork:sdkwork-canvas-sdk` | `mvn dependency:get -Dartifact=com.sdkwork:sdkwork-canvas-sdk:LATEST` | `sdkwork-canvas-sdk-java` | declared |
| Rust | `sdkwork-canvas-sdk` | `cargo add sdkwork-canvas-sdk` | `sdkwork-canvas-sdk-rust` | declared |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [canvas-sdk-integration/SKILL.md](skills/canvas-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-canvas-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
