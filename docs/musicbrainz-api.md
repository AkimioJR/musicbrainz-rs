# MusicBrainz API 本地速查

整理日期：2026-06-11

## 来源

- MusicBrainz API: https://musicbrainz.org/doc/MusicBrainz_API
- MusicBrainz API / Examples: https://musicbrainz.org/doc/MusicBrainz_API/Examples

本文是对以上官方文档的中文整理，便于本项目后续开发时快速查询。遇到行为差异时，以官方文档为准。

## 基础信息

API 根地址：

```text
https://musicbrainz.org/ws/2/
```

MusicBrainz API 是基于 HTTP 的 REST 风格接口，主要用于查询 MusicBrainz 数据库中的音乐元数据。默认返回 XML；如果要 JSON，可以使用任一方式：

```text
Accept: application/json
```

或：

```text
?fmt=json
```

如果同时设置了 `Accept` 和 `fmt`，以 `fmt` 为准。

## 使用规则

- 非商业使用免费；商业使用需要查看 MetaBrainz 商业方案。
- 当前不需要 API key。
- 客户端必须设置有意义的 `User-Agent`。
- 每个客户端应用最多每秒 1 次请求。
- 涉及用户数据或提交数据的请求需要认证。
- 认证可用 OAuth，或在 HTTPS 上使用 Digest authentication。

建议 User-Agent 格式：

```text
AppName/Version ( contact-url-or-email )
```

示例：

```text
musicbrainz-rs/0.1.0 ( https://github.com/your-org/musicbrainz-rs )
```

## 资源类型

核心实体资源：

```text
area
artist
event
genre
instrument
label
place
recording
release
release-group
series
work
url
```

非核心资源：

```text
rating
tag
collection
```

非 MBID 唯一标识查询资源：

```text
discid
isrc
iswc
```

## 三类 GET 请求

### Lookup

按 MBID 查询单个实体。

```text
/<ENTITY_TYPE>/<MBID>?inc=<INC>
```

示例：

```text
https://musicbrainz.org/ws/2/artist/5b11f4ce-a62d-471e-81fc-a69a8278c7da?inc=aliases&fmt=json
```

注意：只有 URL 路径里直接包含实体 MBID 时才是 lookup。带 `artist=<MBID>`、`label=<MBID>` 等查询参数的是 browse；带 `query=<QUERY>` 的是 search。

### Browse

按已知实体 MBID 查询与之直接关联的实体列表。

```text
/<RESULT_ENTITY_TYPE>?<BROWSING_ENTITY_TYPE>=<MBID>&limit=<LIMIT>&offset=<OFFSET>&inc=<INC>
```

示例：

```text
https://musicbrainz.org/ws/2/release?label=47e718e1-7ee4-460c-b1cc-1192a841c6e5&offset=12&limit=2&fmt=json
```

Browse 支持分页：

- `limit` 默认 25，最大 100。
- `offset` 用于翻页。
- release 浏览有额外限制：返回列表的总 track 数通常不超过 500；翻页时最好按本次实际返回的 release 数递增 `offset`，不要固定按 `limit` 递增。

### Search

按查询字符串搜索实体。

```text
/<ENTITY_TYPE>?query=<QUERY>&limit=<LIMIT>&offset=<OFFSET>
```

示例：

```text
https://musicbrainz.org/ws/2/artist?query=artist:nirvana&limit=10&fmt=json
```

Search 的语法较复杂，官方 API 页面将其拆到单独搜索文档中。一般流程是：先 search 找到目标 MBID，再用 lookup 或 browse 获取详细数据。

## Genre 全量查询

`genre` 暂不支持 browse 和 search，但支持全量分页：

```text
/genre/all?limit=<LIMIT>&offset=<OFFSET>
```

也可以返回纯文本类型：

```text
/genre/all?fmt=txt
```

纯文本格式下不支持 `limit` 和 `offset`。

## Lookup 的 inc 参数

`inc` 用于包含更多关联数据。多个值用 `+` 连接：

```text
inc=recordings+labels
```

实体可包含的直接子查询：

| 资源 | 可包含 |
| --- | --- |
| `/ws/2/artist` | `recordings`, `releases`, `release-groups`, `works` |
| `/ws/2/collection` | `user-collections`，包括私有 collection，需认证 |
| `/ws/2/label` | `releases` |
| `/ws/2/recording` | `releases`, `release-groups` |
| `/ws/2/release` | `collections`, `labels`, `recordings`, `release-groups` |
| `/ws/2/release-group` | `releases` |
| 其他核心实体 | 主要依赖通用 `inc` 或 relationship `inc` |

影响子查询详细程度的 `inc`：

| inc | 作用 |
| --- | --- |
| `discids` | 为 release 的 media 包含 disc ID |
| `media` | 为 release 包含 media、track 数和格式 |
| `isrcs` | 为 recording 包含 ISRC |
| `artist-credits` | 为 release 和 recording 包含 artist credit |
| `various-artists` | 仅适用于 `/ws/2/artist?inc=releases`，返回艺人在曲目 artist credit 中出现、但不在 release artist credit 中出现的 release |

通用补充 `inc`：

| inc | 作用 |
| --- | --- |
| `aliases` | 包含 artist、label、area、work 等别名 |
| `annotation` | 包含 annotation |
| `tags`, `ratings` | 包含公开 tags 或 ratings |
| `user-tags`, `user-ratings` | 包含当前认证用户的 tags 或 ratings，需认证 |
| `genres`, `user-genres` | 包含公开 genre 或当前认证用户 genre；genre 本质上是受控 tag |

Lookup 中直接包含的关联实体列表通常限制为 25 条；如果需要更多，请使用 browse。

## Relationship inc

关系可以通过以下 `inc` 请求：

```text
area-rels
artist-rels
event-rels
genre-rels
instrument-rels
label-rels
place-rels
recording-rels
release-rels
release-group-rels
series-rels
url-rels
work-rels
```

这些参数会加载“当前实体”和目标实体类型之间的关系。例如查询 artist 时使用 `work-rels`，会返回 artist 与 work 之间的关系。

额外的层级关系开关：

| inc | 适用场景 |
| --- | --- |
| `recording-level-rels` | release 查询时，加载 release 中 recording 层级的关系 |
| `release-group-level-rels` | release 查询时，加载关联 release group 的关系 |
| `work-level-rels` | recording 或 release 查询时，加载 work 层级关系 |

注意：这些层级参数只是开关，仍需要配合具体关系类型。例如想在 recording 中看到 work 与 artist 的关系，通常需要 `work-rels+work-level-rels+artist-rels` 一起使用。

## Non-MBID lookup

### Disc ID

```text
/discid/<discid>?inc=<INC>&toc=<TOC>
```

返回关联 release 列表，`inc` 与 release lookup 相同。无匹配 release 但有 CD stub 时，默认返回 CD stub；不想包含 CD stub 可加：

```text
cdstubs=no
```

可用 `toc` 做 fuzzy lookup。没有 disc ID 时，可用 `-` 作为占位：

```text
/ws/2/discid/-?toc=1+12+267257+150+22767+41887+58317+72102+91375+104652+115380+132165+143932+159870+174597
```

默认只搜索 CD 格式 medium；要搜索所有格式：

```text
media-format=all
```

TOC 组成：

- 第一首曲目编号，通常为 `1`
- 总曲目数
- leadout sector offset
- 每首曲目的 sector offset，通常第一首从 `150` 开始

### ISRC

```text
/isrc/<isrc>?inc=<INC>
```

返回 recording 列表，`inc` 与 recording lookup 相同。

### ISWC

```text
/iswc/<iswc>?inc=<INC>
```

返回 work 列表，`inc` 与 work lookup 相同。

### URL resource 查询

按 URL 文本查询：

```text
/ws/2/url?resource=<URL>
```

`resource` 可以重复，单次最多 100 个：

```text
/ws/2/url?resource=http://www.madonna.com/&resource=https://www.ladygaga.com/
```

URL 作为 query 参数时需要正确转义；如果 URL 本身已经包含转义或 query 参数，通常需要二次转义。

## Browse 可用关联

| 结果资源 | 可按这些实体 browse |
| --- | --- |
| `/ws/2/area` | `collection` |
| `/ws/2/artist` | `area`, `collection`, `recording`, `release`, `release-group`, `work` |
| `/ws/2/collection` | `area`, `artist`, `editor`, `event`, `label`, `place`, `recording`, `release`, `release-group`, `work` |
| `/ws/2/event` | `area`, `artist`, `collection`, `event`, `place` |
| `/ws/2/genre` | `collection` |
| `/ws/2/instrument` | `collection` |
| `/ws/2/label` | `area`, `collection`, `release` |
| `/ws/2/place` | `area`, `collection` |
| `/ws/2/recording` | `artist`, `collection`, `release`, `work` |
| `/ws/2/release` | `area`, `artist`, `collection`, `label`, `track`, `track_artist`, `recording`, `release-group` |
| `/ws/2/release-group` | `artist`, `collection`, `release` |
| `/ws/2/series` | `collection` |
| `/ws/2/work` | `artist`, `collection` |

`release?track_artist=<MBID>` 是特殊 browse，用于查找某艺人作为曲目 artist credit 出现、但不作为整张 release artist credit 出现的 release。

## Browse 的 inc 参数

| 资源 | 支持的 browse inc |
| --- | --- |
| `/ws/2/area` | `aliases` |
| `/ws/2/artist` | `aliases` |
| `/ws/2/event` | `aliases` |
| `/ws/2/instrument` | `aliases` |
| `/ws/2/label` | `aliases` |
| `/ws/2/place` | `aliases` |
| `/ws/2/recording` | `artist-credits`, `isrcs` |
| `/ws/2/release` | `artist-credits`, `labels`, `recordings`, `release-groups`, `media`, `discids`, `isrcs`，其中 `isrcs` 需配合 `recordings` |
| `/ws/2/release-group` | `artist-credits` |
| `/ws/2/series` | `aliases` |
| `/ws/2/work` | `aliases` |
| `/ws/2/url` | 仅 relationship includes |

Browse 中所有实体还支持：

```text
annotation
tags
user-tags
genres
user-genres
```

除 `area`、`place`、`release`、`series` 外，还支持：

```text
ratings
user-ratings
```

Relationship `inc` 在 browse 中也可用。

## Release / Release Group 过滤

包含 release group 的请求可用 `type` 过滤。包含 release 的请求可用 `type` 和 `status` 过滤。

`status` 可用值：

```text
official
promotion
bootleg
pseudo-release
withdrawn
cancelled
```

`type` 主类型：

```text
album
single
ep
broadcast
other
```

`type` 次类型：

```text
audio drama
audiobook
compilation
demo
dj-mix
field recording
interview
live
mixtape/street
remix
soundtrack
spokenword
```

示例：

```text
https://musicbrainz.org/ws/2/release?artist=65f4f0c5-ef9e-490c-aee3-909e7ae6b2ab&status=bootleg&type=live&fmt=json
```

release group 的 `type` 可以用 `|` 组合：

```text
https://musicbrainz.org/ws/2/release-group?artist=410c9baf-5469-44f6-9852-826524b80c61&type=album|ep&fmt=json
```

按 artist browse release-group 时，还支持：

```text
release-group-status=website-default
release-group-status=all
```

## 提交数据

API 仅支持提交部分数据：

- tags，包括 genres
- ratings
- barcodes
- ISRCs

所有 POST 请求都需要认证。POST URL 中需要包含 `client` 参数，代表提交数据的应用本身，而不是底层客户端库。推荐格式为：

```text
application-version
```

示例：

```text
/ws/2/tag?client=example.app-0.4.7
```

重要限制：

- 数据提交仅 XML API 支持。
- 大多数 MusicBrainz 数据新增应通过网页完成，而不是 API。

## 常用示例请求

以下示例来自官方 Examples 页面，统一补上 `fmt=json` 便于 Rust 客户端开发时调试。

### Area lookup

```text
https://musicbrainz.org/ws/2/area/45f07934-675a-46d6-a577-6f8637a411b1?inc=aliases&fmt=json
```

### Artist lookup

```text
https://musicbrainz.org/ws/2/artist/5b11f4ce-a62d-471e-81fc-a69a8278c7da?inc=aliases&fmt=json
```

### Event lookup

```text
https://musicbrainz.org/ws/2/event/fe39727a-3d21-4066-9345-3970cbd6cca4?inc=aliases+artist-rels+place-rels&fmt=json
```

### Genre lookup

```text
https://musicbrainz.org/ws/2/genre/f66d7266-eb3d-4ef3-b4d8-b7cd992f918b?fmt=json
```

### Instrument lookup

```text
https://musicbrainz.org/ws/2/instrument/dd430e7f-36ba-49a5-825b-80a525e69190?inc=aliases&fmt=json
```

### Label lookup

```text
https://musicbrainz.org/ws/2/label/46f0f4cd-8aab-4b33-b698-f459faf64190?inc=aliases&fmt=json
```

### Place lookup

```text
https://musicbrainz.org/ws/2/place/478558f9-a951-4067-ad91-e83f6ba63e74?inc=aliases&fmt=json
```

### Recording lookup

```text
https://musicbrainz.org/ws/2/recording/b9ad642e-b012-41c7-b72a-42cf4911f9ff?inc=artist-credits+isrcs+releases&fmt=json
```

### Release lookup

```text
https://musicbrainz.org/ws/2/release/59211ea4-ffd2-4ad9-9a4e-941d3148024a?inc=artist-credits+labels+discids+recordings&fmt=json
```

### Release group lookup

```text
https://musicbrainz.org/ws/2/release-group/c9fdb94c-4975-4ed6-a96f-ef6d80bb7738?inc=artist-credits+releases&fmt=json
```

### URL lookup by MBID

```text
https://musicbrainz.org/ws/2/url/46d8f693-52e4-4d03-936f-7ca8459019a7?fmt=json
```

### URL lookup by resource

```text
https://musicbrainz.org/ws/2/url?resource=https://www.nin.com/&fmt=json
```

### Work lookup

```text
https://musicbrainz.org/ws/2/work/b1df2cf3-69a9-3bc0-be44-f71e79b27a22?inc=artist-rels&fmt=json
```

### Browse releases by label

```text
https://musicbrainz.org/ws/2/release?label=47e718e1-7ee4-460c-b1cc-1192a841c6e5&offset=12&limit=2&fmt=json
```

### Release with recording/work relationships

```text
https://musicbrainz.org/ws/2/release/987f3e2d-22a6-4a4f-b840-c80c26b8b91a?inc=artist-credits+labels+recordings+recording-level-rels+work-rels+work-level-rels+artist-rels&fmt=json
```

### Genres, tags, ratings

```text
https://musicbrainz.org/ws/2/artist/db92a151-1ac2-438b-bc43-b82e149ddd50?inc=aliases+genres+tags+ratings&fmt=json
```

### Authenticated tag endpoint

需要认证：

```text
https://musicbrainz.org/ws/2/tag?id=ed35bc92-2b5a-4ddf-96d2-51af9ab239e7&entity=artist&fmt=json
```

## Rust 客户端实现提示

- 默认优先支持 JSON，统一添加 `fmt=json` 或设置 `Accept: application/json`。
- 强制要求调用方配置 `User-Agent`，或库提供可识别的默认值并允许覆盖。
- 客户端内部应做 1 request/second 的节流。
- Lookup 和 browse 要区分建模：lookup 路径里有 MBID，browse 使用 query 参数。
- `inc` 建议建模为枚举或 typed builder，最终用 `+` 拼接。
- Browse 分页结果建议暴露 `limit`、`offset`，并对 release browse 的“按实际返回数量递增 offset”写入文档或迭代器逻辑。
- 认证相关接口和 XML 提交接口可以后置实现，与只读 JSON 查询分层。
