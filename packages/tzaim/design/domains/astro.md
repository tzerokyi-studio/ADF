# Astro — domain effect candidates

| Key | Value |
| --- | --- |
| In | Actual installed toolkit/version/target + authorized subject |
| Shared | [Declarative](declarative.md), [web effects](react.md), [hydration/guards](vue.md), [Tzaim contract](../CONTRACT.md) / [scoped CSS](angular.md#style-scope) |
| Entry | Installed supported API; optional dependency only when selected/authorized |
| Out | Actual artifact/observation/error; runtime proof separate |

## content-collection

| Key | Value |
| --- | --- |
| In | collection name + content schema/loader |
| API | defineCollection with supported loader/schema in actual version; getCollection/getEntry; typed frontmatter; legacy Astro.glob only on supporting version, prefer collection or import.meta.glob when applicable |
| Boundary | validate required fields and actual build/runtime loader; no lost content |
| Out | validated entries |

## critical-preload

| Key | Value |
| --- | --- |
| In | critical asset URL + type |
| API | link rel=preload as=font/image etc; crossorigin when matching fetch mode; correct font MIME/URL; prioritize only required LCP asset |
| Boundary | avoid duplicate/wrong-mode fetch; measure actual load; below-fold images lazy |
| Out | preloaded asset |

## persisted-transition

| Key | Value |
| --- | --- |
| In | matching persistent element + route scope |
| API | ClientRouter in shared head when selected; transition:name stable matching identity; transition:persist for supported retained media/control; reconcile props/state and navigation lifecycle |
| Boundary | no-JS/static fallback; no duplicate playback/listener; reduced motion; do not persist unrelated route state |
| Out | retained element/transition |

## sitemap

| Key | Value |
| --- | --- |
| In | actual public canonical site/routes |
| API | selected @astrojs/sitemap integration and site configuration; omit private/noncanonical routes |
| Boundary | no mandatory install; verify generated URLs and response |
| Out | sitemap |

## rss-feed

| Key | Value |
| --- | --- |
| In | public collection entries + canonical site |
| API | selected @astrojs/rss rss() endpoint pages/rss.xml.ts; map title/link/pubDate/description and valid encoding |
| Boundary | only public authorized content; actual feed valid and served |
| Out | RSS response |

## markdown-pipeline

| Key | Value |
| --- | --- |
| In | content source + intended transformations |
| API | selected @astrojs/mdx for MDX; remarkPlugins/rehypePlugins in actual config; typed frontmatter via collection owner |
| Boundary | untrusted MDX/HTML requires safe trust boundary; no automatic script execution or plugin install |
| Out | rendered content |

