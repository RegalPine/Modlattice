# 门禁运行台账（RUN-LEDGER）

本文件由 `scripts/run-ledger.py` **只追加**维护：每一行对应一次真实执行过的门禁运行，
`execution_id`／`commit_id`／`worktree_digest` 均取自该轮 `scripts/evidence.py` 写出的
`CI-evidence.md`。早期证据文档的执行身份复补（台账 B12-T3b）必须引用本表里真实存在的编号，
`scripts/acceptance-manifest.py` 会交叉核对；引用不存在的编号判 FAILED。

本表不构成通过结论：`test_status=FAILED` 的行同样会被记入，因为失败运行同样是发生过的事实。

| execution_id | commit_id | worktree_digest | 原始日志 SHA-256 | 退出码 | test_status | passed | failed | timestamp | 工具链 |
|---|---|---|---|---|---|---:|---:|---|---|
| `EXEC-b7a8ef8-70077-162722` | `b7a8ef8` | `ff596c163208b999…` | `63049bb1afcc99bc…` | 0 | PASSED | 2167 | 0 | 2026-12-21T16:27:22Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-b8c0121-11687-165508` | `b8c0121` | `4093c31745bd9c1e…` | `2ba0b5e42dbea905…` | 0 | PASSED | 2167 | 0 | 2026-12-21T16:55:08Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-e08fbf1-24418-170259` | `e08fbf1` | `52536981cff9a186…` | `5b142dcbef17ffea…` | 0 | PASSED | 2167 | 0 | 2026-12-21T17:02:59Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-2176379-62297-214409` | `2176379` | `fc9de3ea450ca869…` | `79bfd71b4e352379…` | 0 | PASSED | 2169 | 0 | 2026-12-21T21:44:09Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-abacd60-80449-142845` | `abacd60` | `a9650abfcc7bd468…` | `60a91ef911c49d16…` | 0 | PASSED | 2389 | 0 | 2026-12-22T14:28:45Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-dcfdda4-16727-150654` | `dcfdda4` | `32d8de83736751c0…` | `8bdac3aa8c83b400…` | 0 | PASSED | 2391 | 0 | 2026-12-22T15:06:54Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-28ea7f5-26610-151658` | `28ea7f5` | `fcddd4388e6cfb49…` | `355370ab2642c8cd…` | 0 | PASSED | 2393 | 0 | 2026-12-22T15:16:58Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-df4d32d-82004-182836` | `df4d32d` | `921c292fe501cae7…` | `0ebbd20a22b91c60…` | 0 | PASSED | 2393 | 0 | 2026-12-22T18:28:36Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-7805886-22392-190536` | `7805886` | `edecb0f3a8ed736e…` | `b9b8960d901159d3…` | 0 | PASSED | 2399 | 0 | 2026-12-22T19:05:36Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-31ab877-63627-195217` | `31ab877` | `6840b280e1043e1c…` | `9e44e3005b4c7629…` | 0 | PASSED | 2400 | 0 | 2026-12-22T19:52:17Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-e93d1dd-80619-201325` | `e93d1dd` | `206c33bccb438d3c…` | `47289c92e3405e5d…` | 0 | PASSED | 2400 | 0 | 2026-12-22T20:13:25Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-ce112a7-93591-202449` | `ce112a7` | `2bf13e4427f2b539…` | `f7d911033478ce94…` | 0 | PASSED | 2400 | 0 | 2026-12-22T20:24:49Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-f210c04-08600-203802` | `f210c04` | `307d6c0f47e8d7e2…` | `37f178780491e10a…` | 0 | PASSED | 2400 | 0 | 2026-12-22T20:38:02Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-446218f-19546-204658` | `446218f` | `0eb67920a67e6f74…` | `69a3065a3ab3a386…` | 0 | PASSED | 2400 | 0 | 2026-12-22T20:46:58Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-a83dbc6-49849-230632` | `a83dbc6` | `c4e93fba7c53a87e…` | `deffe8407c0f054a…` | 0 | PASSED | 2400 | 0 | 2026-12-22T23:06:32Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-1c39a18-72500-002929` | `1c39a18` | `f4f295bcca52e931…` | `33ea54c3ce544565…` | 0 | PASSED | 2400 | 0 | 2026-12-23T00:29:29Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-1c39a18-74722-003152` | `1c39a18` | `8b5c5bca5e965ec3…` | `5316c7cda92ec108…` | 0 | PASSED | 2400 | 0 | 2026-12-23T00:31:52Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-1c39a18-81258-003627` | `1c39a18` | `415f0b8fe86d94a7…` | `c2e7fe26e5d5eed9…` | 0 | PASSED | 2400 | 0 | 2026-12-23T00:36:27Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-1c39a18-85244-003852` | `1c39a18` | `f3978ea88d766ca3…` | `99b4e39fd97e87c8…` | 0 | PASSED | 2400 | 0 | 2026-12-23T00:38:52Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-5d30d7e-38602-010635` | `5d30d7e` | `a31c7ba6e548292d…` | `ce7f887bc2438a16…` | 0 | PASSED | 2400 | 0 | 2026-12-23T01:06:35Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-f11d613-59069-012048` | `f11d613` | `64824da7c1c9b329…` | `82c74fd7dc999cd4…` | 0 | PASSED | 2400 | 0 | 2026-12-23T01:20:48Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-cb53075-11904-015538` | `cb53075` | `aa4b5aac6436a40e…` | `bb4c8773c72a6b04…` | 0 | PASSED | 2400 | 0 | 2026-12-23T01:55:38Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-749ee40-50688-022219` | `749ee40` | `8e40d80e75a489d6…` | `808d4fd1b358ae5e…` | 0 | PASSED | 2400 | 0 | 2026-12-23T02:22:19Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-8e7c043-60580-022806` | `8e7c043` | `5a982e2de5dc0518…` | `94191b87d553d586…` | 0 | PASSED | 2400 | 0 | 2026-12-23T02:28:06Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-8bbbbcb-52669-035634` | `8bbbbcb` | `b6083abe06dd6817…` | `79f8d1c7e6775a30…` | 0 | PASSED | 2465 | 0 | 2026-12-23T03:56:34Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-8bbbbcb-64404-041031` | `8bbbbcb` | `a568569d0dc14318…` | `b3aad972b313077f…` | 0 | PASSED | 2465 | 0 | 2026-12-23T04:10:31Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-fe76154-64792-064548` | `fe76154` | `79f8a40716a62e43…` | `b3e72a168fe5f7ef…` | 0 | PASSED | 2529 | 0 | 2026-12-23T06:45:48Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-fe76154-72530-065746` | `fe76154` | `ad2d195a7ec87cbe…` | `b5c3f24a5ac2fbb6…` | 0 | PASSED | 2529 | 0 | 2026-12-23T06:57:46Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-fe76154-05432-075325` | `fe76154` | `990592d8796a712d…` | `da55867886a457d7…` | 0 | PASSED | 2566 | 0 | 2026-12-23T07:53:25Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-fe76154-13082-081135` | `fe76154` | `33a7e0999127fd93…` | `89d39ace33b91d75…` | 0 | PASSED | 2566 | 0 | 2026-12-23T08:11:35Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-1d1c6cd-45348-091256` | `1d1c6cd` | `5ae8beb6aa015fec…` | `55cbc8a0e8846534…` | 0 | PASSED | 2566 | 0 | 2026-12-23T09:12:56Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
| `EXEC-1d1c6cd-63726-104721` | `1d1c6cd` | `e98c9cd223d1ff25…` | `4ca4f8e0eb20e71a…` | 0 | PASSED | 2566 | 0 | 2026-12-23T10:47:21Z | `cargo 1.99.1 (5f94df478 2026-08-27)` / `rustc 1.99.1 (58cf8f9c3 2026-10-13)` / host `aarch64-apple-darwin` |
