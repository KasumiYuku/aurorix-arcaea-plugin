# 工程铁律

本仓一切改动（含 AI 代理）必须遵守下面六条。违反任意一条视为返工。

## 1. 禁止测试通胀

- 不为简单 getter/setter、结构体字段、静态常量、提示文案字面量写测试。
- 每次改动或修 Bug，最多新增 1–3 条直击核心不变量或真实故障的断言。
- 禁止刷屏式雷同回归：同一逻辑换一组输入再开一条测试不算覆盖增加。

## 2. 禁止新建碎片测试文件

- 严禁在 `tests/` 下随手新建顶层 `.rs`（每个都是一个独立二进制，会重复链接整条 Skia 渲染栈）。
- 现有集成入口只有三个，新测试必须加为其子模块：
  - `tests/integration/main.rs`：不画图的契约/仓储/后端测试（Tier 1）；
  - `tests/visual/main.rs`：真实 Skia 光栅 / 黄金图 / 样张断言（Tier 2，`required-features = ["visual-tests"]`）；
  - `tests/official_dark_theme.rs`：官方暗色主题专项，保持现状，不要并入其它入口。
- 纯逻辑单测写在同模块 `#[cfg(test)] mod tests` 内。

## 3. 强制快慢分层

- 默认 `cargo test --lib` 必须秒级跑完。
- 真实 Skia 渲染、PNG 编解码、字体加载、黄金图比对一律挂 `visual-tests` feature（**不进 default**）：
  - `src/` 内：`#[cfg(all(test, feature = "visual-tests"))]`（渲染用例连同它独占的 helper/常量/导入一起隔离）；
  - `tests/` 内：只进 `tests/visual`。
- 绝不允许用 `#[ignore]` 留着白编译白链接。

## 4. 改什么只测什么（定向门禁）

- 改纯逻辑：`cargo test --lib`（几百条，秒级）+ `cargo clippy --all-targets -- -D warnings`。
- 只改某个主题/某张卡片：点名跑那一张，几秒内出结果：
  `cargo test --features visual-tests --test visual <主题或卡片名>`
- 严禁日常 `cargo test --features visual-tests` 全量出图。

## 5. 看效果用 examples，不准冒充 tests

- 0 断言的样张导出/压测脚本一律放 `examples/preview/`，由单一入口 `examples/preview/main.rs` 按名称派发：
  `cargo run --example preview -- <名称>`
  不带参数只打印用法，绝不批量出图。

## 6. 不留红灯烂摊子

- 修改 DTO、文案或主题导致脆皮旧测试失效时，立即更新或删除该冗余断言；绝不把几十条失败测试留在库里。

---

## 本仓现状（照此执行，不要回退）

- `Cargo.toml` 已设 `autotests = false`，声明 `[[test]] integration` / `visual`（`required-features = ["visual-tests"]`）/ `official_dark_theme`（`required-features = ["visual-tests"]`）。
- Tier 1：`cargo test --lib`（397 条）+ `cargo test --test integration`（135 条）。
- Tier 2：`cargo test --features visual-tests --no-run` 可用；单主题过滤见第 4 条。
- 已知既有红灯（身份/DTO 重构在途，非测试分层造成）：lib 层 `commands::theme_cmd::tests::case_015`、`index::tests::a_snapshot_keeps_pack_and_artist_indexes`；integration 层 backend_client/backend_extra/identity_contract/templates 等共 30 条。动到相关代码时必须收口，不得新增。
- 视觉层字体注册有并行竞态，断言统一写成 `fonts >= 1 || aurorix_render::has_font_family(sketch::FONT_BODY)`。
