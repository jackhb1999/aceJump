# AceJump for OpenIDEA

在编辑器中快速跳转到任意位置：输入搜索、实时标注匹配项，然后跳转。支持跳转、
快速跳转、目标、行、单词、向前/向后、EasyMotion 和声明模式。

Jump to any position in the editor: search, tag matches live, then jump. Includes
jump, quick jump, target, line, word, backward/forward, EasyMotion and declaration
modes.

## 模式与快捷键 / Modes and shortcuts

| 模式 / Mode | Windows / Linux | macOS | 说明 / What it does |
| --- | --- | --- | --- |
| 跳转 Jump | `Ctrl+;` | `Cmd+;` | 搜索选区或光标下的单词；只有一个其他匹配时直接跳转，多个时才打开列表（可配置为总是直接跳或总是打开列表）。Search the selection or the word under the caret; jump directly when exactly one other match exists, otherwise open the list. |
| 快速跳转 Quick Jump | `Ctrl+Alt+J` | `Cmd+Alt+J` | 不打开选择器，直接跳到最近的其他匹配（跳过光标所在处），类似 Vim 的 `*`。No picker: jump to the nearest other match, like Vim's `*`. |
| 目标 Target | `Ctrl+Alt+;` | `Cmd+Alt+;` | 跳转并选中整个单词。Jump and select the whole word. |
| 行 Line | `Ctrl+Shift+;` | `Cmd+Shift+;` | 标注附近每行的首个非空白字符、行首和行尾。Tag line starts, first non-blank characters and line ends. |
| 单词 Word | `Ctrl+Alt+W` | `Cmd+Alt+W` | 标注附近每个单词的开头。Tag the start of every nearby word. |
| 向前 Backward | `Ctrl+Alt+B` | `Cmd+Alt+B` | 只匹配光标之前的位置。Search before the caret only. |
| 向后 Forward | `Ctrl+Alt+F` | `Cmd+Alt+F` | 只匹配光标之后的位置。Search after the caret only. |
| EasyMotion | `Ctrl+Alt+M` | `Cmd+Alt+M` | 标注可视区域的单词或行首；默认关闭，在设置中开启。Tag words or line starts in view; off by default. |
| 声明 Declaration | `Ctrl+Alt+G` | `Cmd+Alt+G` | 按光标下符号或输入符号名打开项目索引中的声明。Open the declaration of the symbol under the caret, or search the project index. |
| 清除标签 Clear Tags | `Esc` | `Esc` | 会话进行中清除标签；仅在该会话激活时生效。Clear the tags while a session is active. |

## 操作步骤 / How to use

1. 把光标放到目标附近，或先选中一段文本。
   Put the caret near the target, or select some text first.
2. 按对应快捷键（或从 Find Action 运行命令）。
   Press the shortcut (or run the command from Find Action).
3. 跳转、目标、向前/向后和声明模式会打开**一个原生搜索列表**：输入目标文本，
   匹配会实时在编辑器里重绘标签，列表随输入过滤；回车选择即可跳转。
   Jump、Target、Backward/Forward 和 Declaration 打开**一个原生搜索列表**：输入文本，
   匹配会实时标注并过滤，回车选择跳转。
4. 快速跳转不打开列表：按一次就跳到最近的其他匹配。
   Quick Jump opens no list: one press jumps to the nearest other match.
5. **跳转（Ctrl+;）在默认的 Smart 行为下也会跳过列表**：当选区或光标词只有一个
   其他匹配时直接跳转；只有在多个候选、必须选择时才打开列表。可在设置中改为
   Direct（从不开列表）或 List（总是打开列表）。
   With the default Smart behavior, Jump also skips the list when the selection or
   word has exactly one other match; it opens the list only when a choice is needed.
   Set Direct (never list) or List (always) in Settings.
6. 行、单词和 EasyMotion 直接列出附近或可视区域的目标，选择标签即可。
   Line, Word and EasyMotion list targets near the caret or in view; choose one.
7. 标签以**覆盖式内联标签**绘制，不会挤动文本；`Esc` 取消。
   Tags are drawn as inline labels over the text, so nothing shifts. `Esc` cancels.

## Vim 模式 / Vim mode

- 插件通过 IDE 的 `input-mode-changed` 事件感知 `normal`、`insert`、`visual` 和
  `replace` 模式；非 Vim 环境下，非空选区按可视模式处理。
  The plugin follows Vim mode through `input-mode-changed`. Without Vim, a non-empty
  selection is treated as visual mode.
- EasyMotion 在 **visual** 模式下从选区锚点扩展到所选目标，像一次 Vim motion；
  其他模式下只移动光标。
  In **visual** mode EasyMotion extends the selection from its anchor to the target,
  like a Vim motion; other modes place the caret.
- EasyMotion 默认关闭；关闭后其他模式（包括 Vim 下）照常工作。
  EasyMotion is off by default; when off, every other mode keeps working, including in Vim.
- 快速跳转不打开选择器，适合在 Vim 的 normal/visual 模式下直接使用。
  Quick Jump opens no picker, so it works directly from Vim's normal/visual modes.

## 设置 / Settings

| 设置 / Setting | 默认 / Default | 说明 / Meaning |
| --- | --- | --- |
| 搜索范围 Search scope | 光标附近 Near the caret | 光标附近只搜索上下若干行；整个文档搜索全文。Near the caret searches lines around the caret; Whole document searches the file. |
| 跳转行为 Jump behavior | 智能 Smart | 智能：只有一个其他匹配时直接跳；直接：从不开列表；列表：总是打开列表。Smart: direct when one other match exists; Direct: never list; List: always list. |
| 光标上下搜索行数 Lines around caret | `80` | 搜索范围取“光标附近”时生效，1–500 行。Used by the Near the caret scope (1–500). |
| 智能大小写 Smart case | 开 On | 全小写查询忽略大小写；含大写字母的查询精确匹配。Lowercase queries ignore case; a query with uppercase matches exactly. |
| 标签字符 Tag characters | `jkldfsa` | 用于生成单字母/双字母标签的小写字母。Lowercase letters for one- and two-letter tags. |
| 最大标签数 Maximum tags | `49` | 最多标注的匹配数；上限为标签字符数的平方。Most matches to tag; capped at the alphabet length squared. |
| EasyMotion 模式 EasyMotion mode | 关 Off | 开启 EasyMotion 命令。Enables the EasyMotion command. |
| EasyMotion 标签 EasyMotion labels | 单词 Words | 标注单词首字符或每行首个非空白字符。Label word starts or visible line starts. |

## 限制 / Limitations

- 插件 API 不能拦截编辑器按键，所以搜索在选择列表里输入，而不是盲敲；
  标签选择也是从列表确认。The plugin API cannot intercept editor keystrokes, so the
  query is typed in the search list and the tag is chosen from it.
- EasyMotion 使用编辑器的真实可视行；其他模式使用光标上下可配置的行数。
  EasyMotion labels the editor's visible lines; other modes use a configurable window.
- 需要 OpenIDEA 0.1.63 或更新版本（插件 API 1.26）。Requires OpenIDEA 0.1.63+ (plugin API 1.26).
