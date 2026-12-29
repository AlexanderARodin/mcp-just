# ==============================================================================
# websearch.wip.just - WIP keyless web search via DuckDuckGo's HTML endpoint
# Not ready for use: DDG bot challenges make it unreliable. Needs `python3` + network.
# ==============================================================================

set quiet := true
# Pass recipe parameters to the shebang script as argv (no shell involved).
set positional-arguments

# Search the web via DuckDuckGo; args: <query> [max_results=8]. Prints numbered title, URL, snippet.
search q n="8":
    #!/usr/bin/env python3
    # Shebang recipe: `just` runs this body directly with python3 and, because of
    # `set positional-arguments`, passes the recipe parameters as argv.
    import sys
    import urllib.error
    import urllib.parse
    import urllib.request
    from html.parser import HTMLParser

    ENDPOINT = "https://html.duckduckgo.com/html/"


    class ResultParser(HTMLParser):
        """Collect result__a (title/link) and result__snippet anchors in order."""

        def __init__(self):
            super().__init__(convert_charrefs=True)
            self.results = []
            self._mode = None
            self._href = ""
            self._text = []

        def handle_starttag(self, tag, attrs):
            if tag != "a":
                return
            attrs = dict(attrs)
            classes = (attrs.get("class") or "").split()
            if "result__a" in classes and attrs.get("href"):
                self._mode = "title"
                self._href = attrs["href"]
                self._text = []
            elif "result__snippet" in classes:
                self._mode = "snippet"
                self._text = []

        def handle_data(self, data):
            if self._mode:
                self._text.append(data)

        def handle_endtag(self, tag):
            if tag != "a" or not self._mode:
                return
            # Collapse whitespace and HTML entities (convert_charrefs handles entities).
            text = " ".join("".join(self._text).split())
            if self._mode == "title":
                self.results.append({"title": text, "url": self._href, "snippet": ""})
            elif self.results:
                self.results[-1]["snippet"] = text
            self._mode = None


    def clean_url(href):
        """Turn DDG redirect links into the real target URL; return None for ads."""
        if href.startswith("//"):
            href = "https:" + href
        parsed = urllib.parse.urlparse(href)
        if parsed.netloc.endswith("duckduckgo.com"):
            # Ads use the y.js click tracker; organic results use /l/?uddg=<url>.
            if parsed.path.startswith("/y.js"):
                return None
            target = urllib.parse.parse_qs(parsed.query).get("uddg")
            if target:
                href = urllib.parse.unquote(target[0])
        if not href.startswith(("http://", "https://")):
            return None
        return href


    def main():
        if len(sys.argv) < 2:
            print("usage: search <query> [max_results]", file=sys.stderr)
            return 2
        query = sys.argv[1]
        try:
            limit = int(sys.argv[2]) if len(sys.argv) > 2 else 8
        except ValueError:
            print("max_results must be an integer", file=sys.stderr)
            return 2
        limit = max(1, min(limit, 20))

        url = ENDPOINT + "?" + urllib.parse.urlencode({"q": query})
        req = urllib.request.Request(
            url, headers={"User-Agent": "Mozilla/5.0 (X11; Linux x86_64)"}
        )
        try:
            with urllib.request.urlopen(req, timeout=20) as resp:
                body = resp.read().decode("utf-8", errors="replace")
        except urllib.error.HTTPError as e:
            # HTTP errors (403/429/5xx) usually mean rate limiting or a block.
            print(f"web search failed: HTTP {e.code} from DuckDuckGo", file=sys.stderr)
            return 1
        except (urllib.error.URLError, TimeoutError) as e:
            print(f"web search failed: {e}", file=sys.stderr)
            return 1

        # Rate-limited clients get an HTML CAPTCHA/challenge modal instead of results.
        if "anomaly-modal" in body:
            print(
                "web search failed: DuckDuckGo returned a bot-challenge page (rate limited)",
                file=sys.stderr,
            )
            return 1

        parser = ResultParser()
        parser.feed(body)
        results = []
        for r in parser.results:
            real = clean_url(r["url"])
            if real:
                r["url"] = real
                results.append(r)
            if len(results) >= limit:
                break

        if not results:
            # Empty page usually means a challenge/rate-limit page, not zero hits.
            print(
                "web search failed: no results parsed (DuckDuckGo may be rate limiting)",
                file=sys.stderr,
            )
            return 1

        for i, r in enumerate(results, 1):
            snippet = r["snippet"]
            if len(snippet) > 220:
                snippet = snippet[:217].rstrip() + "..."
            print(f"{i}. {r['title']}")
            print(f"   {r['url']}")
            if snippet:
                print(f"   {snippet}")
        return 0


    sys.exit(main())
