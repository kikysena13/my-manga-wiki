import { useState } from 'react'
import axios from 'axios'
import { useQuery } from '@tanstack/react-query'
import ReactMarkdown from 'react-markdown'
import remarkGfm from 'remark-gfm'
import rehypeRaw from 'rehype-raw'
import { Link, Route, Routes, useNavigate, useParams, useSearchParams } from 'react-router-dom'
import './App.css'

const api = axios.create({ baseURL: import.meta.env.VITE_API_BASE_URL || '' })

type Taxonomy = { slug: string; name: string }
type Article = {
  id: string; slug: string; title: string; description?: string; article_type: string;
  cover_path?: string; categories: Taxonomy[]; tags: Taxonomy[];
  body_markdown?: string; spoiler?: string; metadata?: Record<string, unknown>;
  relations?: { title: string; slug: string }[];
}
type Page<T> = { items: T[]; page: number; page_size: number; total: number }

const getArticles = async (params: Record<string, string | number | undefined>) =>
  (await api.get<Page<Article>>('/api/articles', { params })).data

function imageUrl(path?: string) {
  if (!path) return undefined
  return path.startsWith('/') ? path : `/images/${path.replace(/^images\//, '')}`
}

function Header() {
  const [open, setOpen] = useState(false)
  const [query, setQuery] = useState('')
  const navigate = useNavigate()
  const theme = document.documentElement.dataset.theme
  const toggleTheme = () => {
    const next = document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark'
    document.documentElement.dataset.theme = next
    localStorage.setItem('mayien-theme', next)
  }
  const randomArticle = async (event: React.MouseEvent) => {
    event.preventDefault()
    try {
      const article = (await api.get<Article>('/api/articles/random')).data
      navigate(`/articles/${article.slug}`)
    } catch {
      navigate('/search')
    }
  }
  return (
    <header className="site-header">
      <div className="header-main">
        <form className="header-search" role="search" onSubmit={(event) => { event.preventDefault(); navigate(`/search?q=${encodeURIComponent(query)}`) }}>
          <label className="sr-only" htmlFor="header-query">Search the archive</label>
          <input id="header-query" value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Search the archive…" />
          <button type="submit" aria-label="Search">⌕</button>
        </form>
        <button className="nav-toggle" type="button" aria-expanded={open} onClick={() => setOpen(!open)}>Menu</button>
        <button className="theme-toggle" type="button" aria-label="Switch color theme" onClick={toggleTheme}>{theme === 'dark' ? '☀' : '◐'}</button>
      </div>
      <nav className={open ? 'main-nav open' : 'main-nav'} aria-label="Primary navigation">
        <div className="nav-inner">
          <Link to="/">Main page</Link>
          <Link to="/characters">Characters</Link>
          <Link to="/locations">Locations</Link>
          <Link to="/organizations">Organizations</Link>
          <Link to="/abilities">Abilities</Link>
          <Link to="/events">Events</Link>
          <Link to="/lore">Lore</Link>
          <Link to="/weapons">Weapons</Link>
          <Link to="/chapters">Chapters</Link>
          <Link to="/search">Search</Link>
          <a href="#random" onClick={randomArticle}>Random article</a>
        </div>
      </nav>
    </header>
  )
}

function Loading() { return <div className="state-panel" role="status">Loading archive…</div> }
function ErrorState() { return <div className="state-panel error-state" role="alert">The archive API is unavailable. Start the Rust backend and verify MySQL.</div> }

function ArticleCard({ article }: { article: Article }) {
  const cover = imageUrl(article.cover_path)
  return (
    <article className="entry-card">
      <Link to={`/articles/${article.slug}`}>
        {cover ? <img src={cover} alt={article.title} loading="lazy" /> : <div className="entry-placeholder">{article.title.charAt(0)}</div>}
        <div className="entry-card-copy">
          <p>{article.article_type || 'Entry'}</p>
          <h2>{article.title}</h2>
          {article.description && <span>{article.description}</span>}
        </div>
      </Link>
    </article>
  )
}

function Listing({ title, type, eyebrow }: { title: string; type: string; eyebrow: string }) {
  const query = useQuery({ queryKey: ['articles', type], queryFn: () => getArticles({ type }) })
  return (
    <><header className="page-header"><p className="eyebrow">{eyebrow}</p><h1>{title}</h1></header>
      {query.isLoading ? <Loading /> : query.isError ? <ErrorState /> : (
        <div className="entry-grid">{query.data?.items.map((article) => <ArticleCard key={article.id} article={article} />)}</div>
      )}
    </>
  )
}

function Home() {
  const recent = useQuery({ queryKey: ['home-recent'], queryFn: () => getArticles({ page_size: 8 }) })
  const characters = useQuery({ queryKey: ['home-characters'], queryFn: () => getArticles({ type: 'character', page_size: 4 }) })
  return (
    <div className="home-wrap">
      <section className="home-hero">
        <div className="home-hero-copy">
          <p className="eyebrow">The encyclopedia of Mayien's world</p>
          <h1>The Queen of the Nameless</h1>
          <p className="lede">Explore the people, places, powers, and history of Mayien's original manga universe.</p>
          <div className="hero-actions"><Link className="button button-primary" to="/characters">Browse characters</Link><Link className="text-link" to="/lore">Discover the world →</Link></div>
        </div>
        <Link className="home-feature" to="/articles/characters/mayien">
          <img src="/images/characters/mayien.png" alt="Mayien, Queen of the Nameless" />
          <span className="feature-caption"><small>Featured character</small><strong>Mayien</strong><span>Meet the Queen of the Nameless →</span></span>
        </Link>
      </section>
      <section className="category-section">
        <div className="section-heading"><div><p className="eyebrow">Explore the universe</p><h2>Browse the archive</h2></div></div>
        <div className="category-grid">
          {[['Characters','/characters','人'],['Locations','/locations','地'],['Organizations','/organizations','組'],['Abilities','/abilities','術'],['Events','/events','史'],['Lore','/lore','伝'],['Weapons','/weapons','剣'],['Story arcs','/story-arcs','巻']].map(([name,path,icon]) =>
            <Link className="category-card" key={path} to={path}><span className="category-icon">{icon}</span><span><strong>{name}</strong><small>Explore the archive</small></span><b>→</b></Link>
          )}
        </div>
      </section>
      <div className="home-columns">
        <section className="home-section"><div className="section-heading"><div><p className="eyebrow">People of Mayien's world</p><h2>Featured characters</h2></div><Link className="text-link" to="/characters">All characters →</Link></div>
          {characters.isLoading ? <Loading /> : characters.isError ? <ErrorState /> : <div className="character-grid">{characters.data?.items.map((article) => <ArticleCard key={article.id} article={article} />)}</div>}
        </section>
        <aside className="home-section updates-panel"><div className="section-heading"><div><p className="eyebrow">From the records</p><h2>Recently added</h2></div></div>
          {recent.isLoading ? <Loading /> : recent.isError ? <ErrorState /> : <div className="recent-list">{recent.data?.items.slice(0,6).map((article) => <Link className="recent-item" key={article.id} to={`/articles/${article.slug}`}><span className="recent-type">{article.article_type}</span><span><strong>{article.title}</strong><small>{article.description}</small></span><b>→</b></Link>)}</div>}
        </aside>
      </div>
    </div>
  )
}

function headingId(text: string) {
  return text.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/(^-|-$)/g, '')
}

function ArticleDetail() {
  const params = useParams()
  const slug = params['*'] || params.slug || ''
  const query = useQuery({ queryKey: ['article', slug], queryFn: async () => (await api.get<Article>(`/api/articles/${encodeURIComponent(slug)}`)).data })
  if (query.isLoading) return <Loading />
  if (query.isError) return <ErrorState />
  const article = query.data
  if (!article) return <ErrorState />
  const headings = article.body_markdown?.split('\n').filter((line) => /^#{1,3}\s/.test(line)).map((line) => {
    const level = line.match(/^#+/)![0].length
    const title = line.replace(/^#+\s*/, '').replace(/\*\*/g, '')
    return { level, title, id: headingId(title) }
  }) || []
  const cover = imageUrl(article.cover_path)
  const metadata = article.metadata || {}
  const name = String(metadata.name || article.title)
  const japaneseName = typeof metadata.japanese_name === 'string' ? metadata.japanese_name : ''
  const quote = typeof metadata.quote === 'string' ? metadata.quote : ''
  const infoboxRows: [string, unknown][] = [
    ['Aliases', metadata.aliases],
    ['Titles', metadata.titles],
    ['Age', metadata.age],
    ['Gender', metadata.gender],
    ['Birthday', metadata.birthday],
    ['Height', metadata.height],
    ['Weight', metadata.weight],
    ['Species', metadata.species],
    ['Occupation', metadata.occupation],
    ['Affiliation or Clan', metadata.affiliation_or_clan || metadata.affiliation],
    ['Status', metadata.status],
    ['First appearance', metadata.first_appearance],
  ]
  return (
    <article className="wiki-article">
      <header className="article-header">
        <nav className="breadcrumbs" aria-label="Breadcrumb"><Link to="/">Archive</Link><span>›</span>{article.categories?.[0] && <><Link to={`/${article.categories[0].slug}/`}>{article.categories[0].name}</Link><span>›</span></>}<span>{article.title}</span></nav>
        <div className="article-tabs"><span className="active">Article</span><Link to={`/${article.categories?.[0]?.slug || 'articles'}/`}>{article.categories?.[0]?.name || 'Article'} index</Link><span className="article-type">{article.article_type}</span></div>
        <p className="eyebrow">{article.article_type === 'Character' ? 'Character profile' : article.article_type}</p>
        <h1>{article.title}</h1>
        {article.description && <p className="lede">{article.description}</p>}
      </header>
      <div className="wiki-columns">
        <aside className="article-rail"><nav className="toc-panel"><h2>Contents</h2>{headings.length ? <ol>{headings.map((heading) => <li key={heading.id}><a href={`#${heading.id}`}>{heading.title}</a></li>)}</ol> : <p>Sections will appear here as this entry grows.</p>}</nav></aside>
        <div className="article-main">
          {quote && <blockquote className="character-quote">“{quote}”</blockquote>}
          {article.spoiler && <details className="spoiler"><summary>Spoiler warning — major story information</summary><div>{article.spoiler}</div></details>}
          <div className="article-body"><ReactMarkdown remarkPlugins={[remarkGfm]} rehypePlugins={[rehypeRaw]} components={{
            h1: ({children}) => <h1 id={headingId(String(children))}>{children}</h1>,
            h2: ({children}) => <h2 id={headingId(String(children))}>{children}</h2>,
            h3: ({children}) => <h3 id={headingId(String(children))}>{children}</h3>,
            a: ({href, children, ...props}) => {
              if (!href) return <a {...props}>{children}</a>
              if (href.startsWith('/images/') || href.startsWith('http://') || href.startsWith('https://')) {
                return <a href={href} {...props}>{children}</a>
              }
              if (href.startsWith('/')) {
                const articlePath = href.replace(/^\/([^/]+)\/([^/]+)\/?$/, '/articles/$1/$2')
                if (articlePath !== href) return <Link to={articlePath} {...props}>{children}</Link>
              }
              return <a href={href} {...props}>{children}</a>
            },
          }}>{article.body_markdown || ''}</ReactMarkdown></div>
          {(article.relations?.length ?? 0) > 0 && <section className="related-panel"><h2>Related articles</h2><ul>{article.relations?.map((relation) => <li key={relation.slug}><Link to={`/articles/${relation.slug}`}>{relation.title}</Link></li>)}</ul></section>}
        </div>
        <aside className="infobox">{cover && <img className="infobox-portrait" src={cover} alt={`${name} portrait`} />}<div className="infobox-heading"><h2>{name}</h2>{japaneseName && <p>{japaneseName}</p>}</div>
          {article.article_type === 'Character' && <dl>{infoboxRows.map(([label,value]) => value != null && value !== '' && <div key={label}><dt>{label}</dt><dd>{label === 'Status' && <span className="status-dot" />}{Array.isArray(value) ? value.join(', ') : String(value)}</dd></div>)}</dl>}
          {article.categories?.length > 0 && <div className="tag-list">{article.categories.map((item) => <Link key={item.slug} to={`/categories/${item.slug}`}>{item.name}</Link>)}</div>}
          {article.tags?.length > 0 && <div className="tag-list">{article.tags.map((item) => <Link key={item.slug} to={`/tags/${item.slug}`}>{item.name}</Link>)}</div>}
        </aside>
      </div>
    </article>
  )
}

function SearchPage() {
  const [params] = useSearchParams()
  const [query, setQuery] = useState(params.get('q') || '')
  const search = useQuery({ queryKey: ['search', query], enabled: query.trim().length > 0, queryFn: async () => (await api.get<Page<Article>>('/api/search', { params: { q: query } })).data })
  return <><header className="page-header search-header"><p className="eyebrow">Universe index</p><h1>Search the archive</h1></header><div className="search-page"><form className="search-box" onSubmit={(event) => event.preventDefault()}><label className="sr-only" htmlFor="search-input">Search</label><input id="search-input" value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Search titles, aliases, lore…" autoFocus /></form>
    {!query ? <p id="search-status">Enter a title, character, location, or ability.</p> : search.isLoading ? <Loading /> : search.isError ? <ErrorState /> : <div className="search-results">{search.data?.items.map((article) => <ArticleCard key={article.id} article={article} />)}{search.data?.items.length === 0 && <p>No entries found. Try another name or topic.</p>}</div>}
  </div></>
}

function TaxonomyPage({ kind }: { kind: 'categories' | 'tags' }) {
  const { slug } = useParams()
  const query = useQuery({ queryKey: [kind, slug], queryFn: () => getArticles({ [kind === 'categories' ? 'category' : 'tag']: slug }) })
  return <><header className="page-header"><p className="eyebrow">{kind}</p><h1>{slug?.replace(/-/g,' ')}</h1></header>{query.isLoading ? <Loading /> : query.isError ? <ErrorState /> : <div className="entry-grid">{query.data?.items.map((article) => <ArticleCard key={article.id} article={article} />)}</div>}</>
}

export default function App() {
  const initialTheme = localStorage.getItem('mayien-theme') || 'light'
  document.documentElement.dataset.theme = initialTheme
  return (
    <><Header /><main id="main"><Routes>
      <Route path="/" element={<Home />} />
      <Route path="/characters" element={<Listing title="Characters" type="character" eyebrow="People of Mayien's world" />} />
      <Route path="/locations" element={<Listing title="Locations" type="location" eyebrow="Realms and landmarks" />} />
      <Route path="/organizations" element={<Listing title="Organizations" type="organization" eyebrow="Factions and courts" />} />
      <Route path="/abilities" element={<Listing title="Abilities" type="ability" eyebrow="Arts and techniques" />} />
      <Route path="/events" element={<Listing title="Events" type="event" eyebrow="History-changing moments" />} />
      <Route path="/lore" element={<Listing title="Lore" type="lore" eyebrow="Myths and history" />} />
      <Route path="/weapons" element={<Listing title="Weapons" type="weapon" eyebrow="Relics and armaments" />} />
      <Route path="/species" element={<Listing title="Species" type="species" eyebrow="People and beings" />} />
      <Route path="/story-arcs" element={<Listing title="Story arcs" type="story_arc" eyebrow="Follow the chronicle" />} />
      <Route path="/chapters" element={<Listing title="Chapters" type="chapter" eyebrow="The serialized story" />} />
      <Route path="/search" element={<SearchPage />} />
      <Route path="/categories/:slug" element={<TaxonomyPage kind="categories" />} />
      <Route path="/tags/:slug" element={<TaxonomyPage kind="tags" />} />
      <Route path="/articles/*" element={<ArticleDetail />} />
      <Route path="*" element={<div className="state-panel"><h1>Page not found</h1><Link to="/">Return to the archive</Link></div>} />
    </Routes></main><footer className="site-footer"><div><strong>MAYIEN</strong><p>Queen of the Nameless</p></div><nav><Link to="/characters">Characters</Link><Link to="/story-arcs">Story arcs</Link><Link to="/chapters">Chapters</Link><Link to="/search">Search</Link></nav></footer></>
  )
}
