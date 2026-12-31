# AceJump for OpenIDEA

Jump to any position in the current editor with a few keystrokes. Matches are
tagged inline; type a tag to move the caret there.

> Based on [acejump/AceJump](https://github.com/acejump/AceJump) and built with
> the [OpenIDEA plugin API](https://openidea.sh/en/plugins).

English | [中文](#中文)

## Features

- **Jump** — search the current editor (smart case) for the selected text, or
  the word under the caret when nothing is selected, and jump to a match. With
  the default `Smart` behavior it jumps straight to the only other match and
  opens the list only when a choice is needed.
- **Quick Jump** — jump to the nearest other occurrence of the selected text or
  the word under the caret, without opening the picker (like Vim's `*`).
- **Target** — jump and select the whole word at the match.
- **Line** — tag the first non-whitespace character, start and end of each
  nearby line; no search string needed.
- **Word** — tag the start of every word nearby; no search string needed.
- **Backward / Forward** — restrict search to matches before / after the caret.
- **EasyMotion** (off by default) — label every word (or line start) in the
  visible editor and pick one. In Vim's visual mode the target extends the
  selection like a motion; otherwise it places the caret. Enable it in
  Settings; the other modes keep working in Vim either way.
- **Declaration** — search the project index (starting from the symbol under
  the caret or in the selection) and open the chosen declaration.
- Ergonomic one- or two-letter tags (default `j k l d f s a`, configurable),
  drawn as inline labels over each match so the text never shifts.
- `Escape` clears tags while an AceJump session is active.

## Usage

Run a mode (shortcut or Find Action) and a single native search list opens.
Type the text to jump to: as you type, every match in the window is tagged in
the editor and the list shows them, nearest first. The list starts with the
selected text, or the word under the caret when nothing is selected, so Enter
jumps to the nearest match at once. With the default `Smart` Jump behavior,
`Ctrl+;` skips the list when the selection or word has exactly one other match.
Line and Word modes list nearby targets; EasyMotion labels the visible editor;
Declaration searches the project index. Quick Jump skips the list entirely and
moves to the nearest other occurrence. `Escape` cancels.

| Action | Windows / Linux | macOS |
| --- | --- | --- |
| AceJump: Jump to Symbol | `Ctrl+;` | `Cmd+;` |
| AceJump: Quick Jump | `Ctrl+Alt+J` | `Cmd+Alt+J` |
| AceJump: Jump and Select Word | `Ctrl+Alt+;` | `Cmd+Alt+;` |
| AceJump: Line Mode | `Ctrl+Shift+;` | `Cmd+Shift+;` |
| AceJump: Word Mode | `Ctrl+Alt+W` | `Cmd+Alt+W` |
| AceJump: Search Backward | `Ctrl+Alt+B` | `Cmd+Alt+B` |
| AceJump: Search Forward | `Ctrl+Alt+F` | `Cmd+Alt+F` |
| AceJump: EasyMotion | `Ctrl+Alt+M` | `Cmd+Alt+M` |
| AceJump: Go to Declaration | `Ctrl+Alt+G` | `Cmd+Alt+G` |

Default bindings are dropped if the IDE or another keymap already uses them;
rebind them under **Settings › Keymap › AceJump**.

## Settings

The plugin has its own page under **Settings › Plugins › AceJump** (also
reachable with the **AceJump: Open Settings** action). Values are read on every
invocation, so changes take effect immediately, and can be overridden per
project.

| Setting | Default | Meaning |
| --- | --- | --- |
| Search scope | `Near the caret` | `Near the caret` tags matches in the lines around the caret; `Whole document` searches the entire file. |
| Jump behavior | `Smart` | `Smart` jumps straight to the only other match and opens the list when several remain; `Direct` never opens the list; `List` always does. Applies to `Ctrl+;` only. |
| Lines around caret to search | `80` | How many lines above and below the caret are searched (1–500), for the `Near the caret` scope. |
| Smart case | `true` | Lowercase queries ignore case; a query with an uppercase letter matches exactly. Off means always ignore case. |
| Characters used for tags | `jkldfsa` | Lowercase letters used to build one- and two-letter tags, in order. Invalid values fall back to the default. |
| Maximum number of tags | `49` | Upper bound on tagged matches; capped at `alphabet length²`. |
| EasyMotion labels | `Words` | `Words` labels every word start, `Lines` every visible line start. In Vim's visual mode the target extends the selection. |
| EasyMotion mode | `off` | Enables the EasyMotion command. While off, the search modes keep working, including in Vim. |

### API limitations

OpenIDEA plugins cannot intercept raw editor keystrokes, so AceJump cannot be
reproduced one-to-one. Instead, one native search picker is the input: every
query is sent back to the plugin while the picker is open, which finds the
matches and redraws their inline tags in the editor live. The tags are drawn
over the text, so it never shifts, and the last step is choosing a row (Enter)
rather than typing the tag letter. EasyMotion reads the editor's visible line
range for its labels; the other modes use a configurable window around the
caret (80 lines by default). Requires plugin API 1.26 (OpenIDEA 0.1.63 or
newer) for the live search picker.

### Vim mode

The plugin follows the editor's Vim mode through the `input-mode-changed`
event (the `events.input` capability). In **visual** mode EasyMotion extends
the current selection from its anchor to the chosen target, like a Vim motion;
in normal, insert and replace modes it places the caret. Without Vim, a
non-empty selection counts as visual mode. The mode is remembered until the
next change; after the plugin instance is reclaimed it falls back to the
selection rule until the next event.

## Build and develop

Prerequisites: Rust via rustup, OpenIDEA installed.

```sh
cargo install --locked --git https://github.com/l0ng-ai/openidea ide-host --bin openidea-plugin
cargo test
openidea-plugin build
openidea-plugin link
```

After `openidea-plugin link`, allow the plugin in **Settings › Plugins**, then
run a command from Find Action. Rebuild and use **Reload from disk** after each
change.

### Code layout

The crate follows the
[Google Rust style guide](https://google.github.io/styleguide/rustguide.html):
flat `src/*.rs` modules, `rustfmt` formatting (`rustfmt.toml`), no glob imports
outside tests, named fields instead of semantic tuples, and module-local unit
tests. The package split mirrors the original AceJump:

| Module | Responsibility |
| --- | --- |
| `action` | IDE command entry points and plugin registration |
| `boundaries` | Line spans and the search window around the caret |
| `config` | Settings page values |
| `input` | Jump modes and the search prompts |
| `search` | Match finding and tag assignment |
| `session` | One jump session, from query to caret move |
| `view` | Editor decorations and the search-picker rows |
| `ace_util` | Shared text helpers |

Run `cargo fmt --check` before committing.

## Publish

1. Create an Ed25519 publisher key: `openidea-plugin keygen <publisher>.key`
   (keep the private key secret).
2. Set `homepage` in `plugin.toml` to this repository's public URL, rebuild,
   then sign:
   `openidea-plugin pack . --key <publisher>.key --publisher <publisher>`.
3. Attach the resulting `.oiplugin` to a GitHub release and note its SHA-256.
4. Open a PR in
   [l0ng-ai/openidea-plugins](https://github.com/l0ng-ai/openidea-plugins)
   adding `publishers/<publisher>.toml` (first time only) and
   `plugins/jackhb1999.acejump.toml` with the package URL and checksum.

This plugin requests only low/medium-risk capabilities and needs no network,
process, filesystem or clipboard access.

Because the project is GPL-3.0, every release must keep the corresponding
source available: publish from this repository (or link to it from the release)
and include `LICENSE`, `LICENSE.md`, `NOTICE` and `THIRD_PARTY_LICENSES.md` in
the package.

## 中文

在编辑器中快速跳转到任意位置：输入搜索后实时标注匹配项，选择目标即可跳转。

- **跳转**：打开原生搜索列表，输入目标文本；匹配会实时在编辑器中标注，最近者优先（默认带入选区或光标下的单词）。
- **快速跳转**：按选区或光标下的单词直接跳到最近的其他匹配，不打开选择器（类似 Vim 的 `*`）。
- **目标模式**：跳转并选中整个单词。
- **行模式**：标记附近每一行的首个非空白字符、行首和行尾。
- **单词模式**：标记附近每个单词的开头。
- **向前 / 向后搜索**：只匹配光标之前 / 之后的位置。
- **EasyMotion**（默认关闭，可在设置中开启）：为可视区域内每个单词（或行首）加标签并选择；Vim 可视模式下像 motion 一样扩展选区，其他模式移动光标。
- **声明跳转**：输入符号名（默认取光标下的符号或选区）打开其在项目索引中的声明。
- 按 `Escape` 清除标签。

**设置**：`Settings › Plugins › AceJump` 中有独立设置页（也可运行
`AceJump: Open Settings`），可调整搜索范围（光标附近 / 整个文档）、搜索行数
（默认 80）、智能大小写、标签字符（默认 `jkldfsa`）、最大标签数（默认 49）、
EasyMotion 模式（默认关闭）和标签粒度（单词 / 行）。设置即时生效，并支持项目级覆盖。

由于插件 API 不支持直接拦截编辑器按键，交互改为单一的原生搜索列表：
输入的每个查询都会回传给插件，匹配被实时查找并在编辑器里重绘标签，列表随输入过滤；
最后一步是选择列表项（回车跳转），而不是直接敲标签字母。这已是当前 API 能做到的
最接近 AceJump 的形态（需 OpenIDEA 0.1.63+，即插件 API 1.26）。EasyMotion 使用
编辑器的真实可视行，其他模式按光标上下若干行（默认 80）近似。

**Vim 模式**：插件通过 `input-mode-changed` 事件（`events.input` 权限）感知
编辑器的 Vim 模式。在 **visual** 模式下，EasyMotion 会从选区锚点扩展到所选目标，
如同 Vim motion；normal / insert / replace 模式下只移动光标。非 Vim 环境下，
非空选区按可视模式处理。模式会保持到下一次变化；插件实例被回收后会暂时回退到
「按选区判断」的规则，直到收到新事件。

权限说明：

- `editor.read`：读取当前文档、选区与可视行，以计算匹配和 EasyMotion 目标。
- `project.read`：在编辑器中绘制覆盖式标签。
- `events.input`：跟踪 Vim 模式，使 EasyMotion 在可视模式下扩展选区。

构建、调试和发布步骤同上。

**许可**：GPL-3.0（见 `LICENSE`）；OpenIDEA SDK 为 Apache-2.0（见
`LICENSE.md` 与 `NOTICE`）。图标基于 AceJump 项目的 logo 绘制，随本项目以
GPL-3.0 发布。

## License

**GPL-3.0-only** — see [LICENSE](LICENSE). The project is inspired by
[AceJump](https://github.com/acejump/AceJump), which is also GPL-3.0, and its
icon derives from the AceJump logo.

The OpenIDEA plugin SDK this package builds on is Apache-2.0; see
[LICENSE.md](LICENSE.md), [NOTICE](NOTICE) and
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).


## 参考
* 插件仓库 https://github.com/l0ng-ai/openidea-plugins
* Acejump https://github.com/acejump/AceJump

