# AceJump for OpenIDEA

Jump to any position in the current editor with a few keystrokes. Matches are
tagged inline; type a tag to move the caret there.

> Based on [acejump/AceJump](https://github.com/acejump/AceJump) and built with
> the [OpenIDEA plugin API](https://openidea.sh/en/plugins).

English | [中文](#中文)

## Features

- **Jump** — search the current editor (smart case) and jump to a match.
- **Target** — jump and select the whole word at the match.
- **Line** — tag the first non-whitespace character, start and end of each
  nearby line; no search string needed.
- **Word** — tag the start of every word nearby; no search string needed.
- **Backward / Forward** — restrict search to matches before / after the caret.
- **Declaration** — pick a symbol from the project index and jump to its
  declaration.
- Ergonomic one- or two-letter tags (default `j k l d f s a`, configurable),
  drawn as editor decorations next to each match.
- `Escape` clears tags while an AceJump session is active.

## Usage

Run a mode (shortcut or Find Action), type the search string in the dialog,
then choose the tag shown next to a match in the editor. Line and Word modes
skip the search step.

| Action | Windows / Linux | macOS |
| --- | --- | --- |
| AceJump: Jump to Symbol | `Ctrl+;` | `Cmd+;` |
| AceJump: Jump and Select Word | `Ctrl+Alt+;` | `Cmd+Alt+;` |
| AceJump: Line Mode | `Ctrl+Shift+;` | `Cmd+Shift+;` |
| AceJump: Word Mode | `Ctrl+Alt+W` | `Cmd+Alt+W` |
| AceJump: Search Backward | `Ctrl+Alt+B` | `Cmd+Alt+B` |
| AceJump: Search Forward | `Ctrl+Alt+F` | `Cmd+Alt+F` |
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
| Lines around caret to search | `80` | How many lines above and below the caret are searched (constrained to 1–500). |
| Characters used for tags | `jkldfsa` | Unique lowercase letters used to build one- and two-letter tags. Invalid values fall back to the default. |
| Maximum number of tags | `49` | Upper bound on tagged matches; capped at `alphabet length²`. |
| Smart case search | `true` | Lowercase queries ignore case; an uppercase query becomes case-sensitive. Off means always case-insensitive. |

### API limitations

OpenIDEA plugins cannot intercept raw editor keystrokes and do not expose the
editor's pixel viewport. Therefore the search string is entered in a native
input dialog, the tag is chosen in a picker, and "visible" means a configurable
window of lines around the caret (80 by default). The tagging, mode set and
jumping behavior otherwise follow AceJump.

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
| `view` | Editor decorations and the picker |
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
   `plugins/jack.acejump.toml` with the package URL and checksum.

This plugin requests only low/medium-risk capabilities and needs no network,
process, filesystem or clipboard access.

## 中文

在编辑器中快速跳转到任意位置：搜索后为每个匹配项打上标签，输入标签即可跳转。

- **跳转**：智能大小写搜索并跳转。
- **目标模式**：跳转并选中整个单词。
- **行模式**：标记附近每一行的首个非空白字符、行首和行尾。
- **单词模式**：标记附近每个单词的开头。
- **向前 / 向后搜索**：只匹配光标之前 / 之后的位置。
- **声明跳转**：从项目索引中选择符号并跳到其声明。
- 按 `Escape` 清除标签。

**设置**：`Settings › Plugins › AceJump` 中有独立设置页（也可运行
`AceJump: Open Settings`），可调整搜索行数（默认 80）、标签字符（默认
`jkldfsa`）、最大标签数（默认 49）和智能大小写。设置即时生效，并支持项目级覆盖。

由于 OpenIDEA 插件 API 不支持直接拦截编辑器按键，也无法读取像素级可视区域，
搜索词和标签分别在输入框与选择器中确认，标签仍会直接绘制在编辑器里；「可见」
范围按光标上下若干行（默认 80）近似。

权限说明：

- `editor.read`：读取当前文档与光标位置，以计算匹配位置。
- `project.read`：在编辑器中绘制标签装饰。

构建、调试和发布步骤同上。

## License

MIT — see [LICENSE](LICENSE).


## 参考
* 插件仓库 https://github.com/l0ng-ai/openidea-plugins
* Acejump https://github.com/acejump/AceJump

