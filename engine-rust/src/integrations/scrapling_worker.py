"""Extract bounded results from authorized HTML or a selected owned Chromium page."""
import json
import logging
import re
import sys
import time
from importlib.metadata import version
from urllib.parse import urljoin, urlsplit

from lxml import etree as lxml_etree
from lxml import html as lxml_html
from scrapling.parser import Selector


LOG = logging.getLogger('scrapling-worker')


SNAPSHOT = r"""({origin, limit, pierceShadow}) => {
    if (location.origin !== origin || !document.documentElement) return null;
    const serialize = (root) => {
        const VOID = new Set(['area','base','br','col','embed','hr','img','input','link','meta','param','source','track','wbr']);
        const RAW = new Set(['script','style']);
        const escAttr = (v) => String(v).replace(/&/g, '&amp;').replace(/"/g, '&quot;');
        const escText = (v) => String(v).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
        let out = '';
        const walk = (n, depth, raw) => {
            if (depth > 64 || out.length > limit) return;
            if (n.nodeType === Node.TEXT_NODE) {
                const value = n.nodeValue || '';
                out += raw ? value : escText(value);
                return;
            }
            if (n.nodeType === Node.COMMENT_NODE) {
                out += '<!--' + (n.nodeValue || '').replace(/-->/g, '-- >') + '-->';
                return;
            }
            if (n.nodeType !== Node.ELEMENT_NODE) return;
            const tag = n.tagName.toLowerCase();
            out += '<' + tag;
            for (const attr of n.attributes) {
                out += ' ' + attr.name + '="' + escAttr(attr.value) + '"';
            }
            out += '>';
            if (VOID.has(tag)) return;
            const childRaw = raw || RAW.has(tag);
            if (n.shadowRoot && n.shadowRoot.mode === 'open') {
                out += '<template shadowrootmode="open">';
                for (const c of n.shadowRoot.childNodes) walk(c, depth + 1, false);
                out += '</template>';
            }
            for (const c of n.childNodes) walk(c, depth + 1, childRaw);
            out += '</' + tag + '>';
        };
        walk(root, 0, false);
        return out;
    };
    const html = pierceShadow ? serialize(document.documentElement) : document.documentElement.outerHTML;
    const bytes = new Uint8Array(limit);
    const {read, written} = new TextEncoder().encodeInto(html, bytes);
    return [new TextDecoder().decode(bytes.subarray(0, written)), read < html.length, location.href];
}"""


def cdp_wait_state(load_dom):
    return 'load' if load_dom else 'domcontentloaded'


def flatten_shadow_templates(html):
    if not html or 'shadowrootmode' not in html.lower():
        return html
    try:
        tree = lxml_html.fromstring(html)
    except lxml_etree.ParserError:
        return html
    templates = tree.xpath('//template[translate(@shadowrootmode,"OPEN","open")="open"]')
    if not templates:
        return html
    for template in reversed(templates):
        parent = template.getparent()
        if parent is None:
            continue
        index = parent.index(template)
        if template.text:
            if index > 0:
                prev = parent[index - 1]
                prev.tail = (prev.tail or '') + template.text
            else:
                parent.text = (parent.text or '') + template.text
        children = list(template)
        for offset, child in enumerate(children):
            parent.insert(index + offset, child)
        if template.tail:
            if children:
                children[-1].tail = (children[-1].tail or '') + template.tail
            elif index > 0:
                prev = parent[index - 1]
                prev.tail = (prev.tail or '') + template.tail
            else:
                parent.text = (parent.text or '') + template.tail
        parent.remove(template)
    return lxml_html.tostring(tree, encoding='unicode')


def cdp_snapshot(request):
    try:
        from scrapling.fetchers import RemoteSession
    except ImportError:
        return 'cdp_runtime_missing', None
    endpoint = request['endpoint']
    url = urlsplit(endpoint)
    if (url.scheme != 'ws' or url.hostname != '127.0.0.1' or not url.port
            or url.username or url.password or url.query or url.fragment
            or not re.fullmatch(r'/devtools/browser/[A-Za-z0-9-]+', url.path)):
        return 'cdp_unavailable', None
    pierce_shadow = bool(request.get('pierce_shadow', False))
    load_dom = bool(request.get('load_dom', False))
    wait_state = cdp_wait_state(load_dom)
    try:
        with RemoteSession(cdp_url=endpoint, new_context=request['new_context']) as remote:
            # A separate context has no copy of the selected existing tab.
            # Read that tab through a temporary CDP session, never by navigating it.
            for context in remote.browser.contexts:
                for page in context.pages:
                    channel = context.new_cdp_session(page)
                    try:
                        if channel.send('Target.getTargetInfo')['targetInfo']['targetId'] != request['target']:
                            continue
                        if load_dom:
                            page.wait_for_load_state(wait_state)
                        result = page.evaluate(SNAPSHOT, {
                            'origin': request['origin'],
                            'limit': request['html_limit'],
                            'pierceShadow': pierce_shadow,
                        })
                        return (None, result) if result else ('origin_denied', None)
                    finally:
                        channel.detach()
            return 'page_closed', None
    except Exception:
        return 'cdp_unavailable', None


def page_links(selector, base_url):
    base = selector.css('base[href]::attr(href)').get()
    if base:
        try:
            candidate = urljoin(base_url or '', base)
            # Parsing the port is deliberately eager: urlsplit itself accepts invalid ports.
            parsed_base = urlsplit(candidate)
            _ = parsed_base.port
            if parsed_base.scheme in ('http', 'https') and not parsed_base.hostname:
                raise ValueError('HTTP base URL has no hostname')
            base_url = candidate
        except ValueError:
            LOG.warning('Ignoring a malformed page base URL')
    invalid = 0
    for anchor in selector.css('a[href]::attr(href), area[href]::attr(href)'):
        href = anchor.get()
        if not href:
            continue
        try:
            link = urljoin(base_url or '', href)
            parsed = urlsplit(link)
            _ = parsed.port
            if (parsed.scheme in ('http', 'https') and parsed.hostname
                    and parsed.username is None and parsed.password is None):
                yield link
        except ValueError:
            invalid += 1
            continue
    if invalid:
        LOG.warning('Ignored %d malformed page links', invalid)


def extract(request):
    if request['schema_version'] != 1:
        raise ValueError('Unsupported schema version')
    result = dict(schema_version=1, job_id=request['job_id'], status='succeeded',
                  rows=[], warnings=[], links=[], truncated=request['truncated'],
                  runtime_version=version('scrapling'))
    html = request['html_snapshot']
    base_url = request.get('base_url')
    pierce_shadow = bool(request.get('pierce_shadow', False))
    if request.get('cdp'):
        code, snapshot = cdp_snapshot(request['cdp'])
        if code:
            result.update(status='failed', failure_code=code)
            return result
        html, result['truncated'], current_url = snapshot
        base_url = base_url or current_url.split('?', 1)[0].split('#', 1)[0]
    if pierce_shadow and html:
        html = flatten_shadow_templates(html)
    adaptive = request.get('adaptive', False)
    # A worker owns one request. Keep adaptive selector storage inside its private scratch directory.
    selector = Selector(html or "<html></html>", url=base_url, adaptive=adaptive,
                        storage_args={'storage_file': 'adaptive.db'} if adaptive else None)
    remaining = min(request['max_bytes'], 32768)
    xpath_tree = None
    try:
        for expression in request['selectors']:
            if expression.startswith('xpath='):
                expression = expression[6:]
                xpath = True
            else:
                xpath = expression.startswith(('/', './', '(')) or bool(re.match(r'(?:string|count|boolean|number|normalize-space)\s*\(', expression))
            if xpath:
                if xpath_tree is None:
                    try:
                        # Keep the existing fragment context and comments for scalar XPath.
                        xpath_tree = lxml_html.fromstring(html or '<html></html>')
                    except lxml_etree.ParserError:
                        # Only rootless input needs Scrapling's normalized empty document.
                        xpath_tree = lxml_html.fromstring(selector.html_content)
                found = xpath_tree.xpath(expression, smart_strings=False)
                if isinstance(found, list):
                    matches = (node.get() for node in selector.xpath(expression, adaptive=adaptive, auto_save=adaptive))
                else:
                    value = str(found).lower() if isinstance(found, bool) else str(found)
                    matches = (value,)
            else:
                matches = (node.get() for node in selector.css(expression, adaptive=adaptive, auto_save=adaptive))
            row = []
            for item in matches:
                if len(row) >= 200 or remaining <= 0:
                    result['truncated'] = True
                    break
                if item is None:
                    continue
                data = item.encode('utf-8')
                if len(data) > remaining:
                    result['truncated'] = True
                    row.append(data[:remaining].decode('utf-8', errors='ignore'))
                    remaining = 0
                    break
                row.append(item)
                remaining -= len(data)
            result['rows'].append(row)
        if request.get('extract_links'):
            seen_links = set()
            for link in page_links(selector, base_url):
                if link in seen_links:
                    continue
                size = len(link.encode('utf-8'))
                if len(result['links']) >= 128 or size > remaining:
                    result['truncated'] = True
                    break
                seen_links.add(link)
                result['links'].append(link)
                remaining -= size
    except Exception:
        LOG.warning('Rejected an invalid CSS or XPath selector')
        result.update(status='invalid_selector', rows=[], links=[], warnings=['Invalid CSS or XPath selector'])
    LOG.debug('Completed extraction with %d selector rows and %d links',
              len(result['rows']), len(result['links']))
    return result


if __name__ == '__main__':
    logging.Formatter.converter = time.gmtime
    logging.basicConfig(level=logging.INFO, format='%(asctime)s UTC %(levelname)s %(message)s')
    try:
        LOG.info('Starting bounded extraction worker')
        with open(sys.argv[1], encoding='utf-8') as source:
            request = json.load(source)
        result = extract(request)
        print(json.dumps(result, ensure_ascii=True, separators=(',', ':')))
        LOG.info('Finished bounded extraction worker with status %s', result['status'])
    except Exception as error:
        # Exception text can contain selected page content, paths or connection information.
        LOG.error('Extraction worker failed with %s', type(error).__name__)
        raise SystemExit(1) from None
