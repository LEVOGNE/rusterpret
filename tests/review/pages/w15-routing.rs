use std::collections::{BTreeMap, HashMap};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum Segment {
    Literal(String),
    Parameter { name: String, kind: Kind },
    Rest(String),
}
#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Text,
    Number,
    Slug,
}
#[derive(Debug, Clone, PartialEq)]
enum Value {
    Text(String),
    Number(u64),
}
type Parameters = BTreeMap<String, Value>;
type Handler = Box<dyn Fn(&Request, &Parameters) -> Response>;
struct Route {
    method: &'static str,
    pattern: Vec<Segment>,
    handler: Handler,
    name: &'static str,
}
#[derive(Debug, Default)]
struct Request {
    method: String,
    path: String,
    query: BTreeMap<String, String>,
    headers: HashMap<String, String>,
    cookies: BTreeMap<String, String>,
}
#[derive(Debug, PartialEq)]
struct Response {
    status: u16,
    headers: Vec<(String, String)>,
    body: String,
}
impl fmt::Display for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = match self.status {
            200 => "OK",
            301 => "Moved Permanently",
            400 => "Bad Request",
            404 => "Not Found",
            405 => "Method Not Allowed",
            _ => "Unknown",
        };
        writeln!(f, "HTTP/1.1 {} {reason}", self.status)?;
        for (name, value) in &self.headers {
            writeln!(f, "{name}: {value}")?;
        }
        write!(f, "Content-Length: {}\n\n{}", self.body.len(), self.body)
    }
}
struct Router {
    routes: Vec<Route>,
}
impl Router {
    fn pattern(text: &str) -> Vec<Segment> {
        text.split('/')
            .filter(|part| !part.is_empty())
            .map(|part| {
                if let Some(name) = part.strip_prefix('*') {
                    Segment::Rest(name.to_string())
                } else if let Some(inner) = part.strip_prefix('{').and_then(|p| p.strip_suffix('}')) {
                    let (name, kind) = inner.split_once(':').unwrap_or((inner, "text"));
                    Segment::Parameter { name: name.to_string(), kind: match kind { "int" => Kind::Number, "slug" => Kind::Slug, _ => Kind::Text } }
                } else {
                    Segment::Literal(part.to_string())
                }
            })
            .collect()
    }
    fn add(&mut self, method: &'static str, pattern: &str, name: &'static str, handler: impl Fn(&Request, &Parameters) -> Response + 'static) -> &mut Self {
        self.routes.push(Route { method, pattern: Self::pattern(pattern), handler: Box::new(handler), name });
        self
    }
    fn matches(pattern: &[Segment], parts: &[&str]) -> Option<Parameters> {
        let mut parameters = Parameters::new();
        let mut parts_iter = parts.iter();
        for segment in pattern {
            match segment {
                Segment::Rest(name) => {
                    parameters.insert(name.clone(), Value::Text(parts_iter.by_ref().copied().collect::<Vec<_>>().join("/")));
                    return Some(parameters);
                }
                Segment::Literal(text) => {
                    if !parts_iter.next()?.eq_ignore_ascii_case(text) {
                        return None;
                    }
                }
                Segment::Parameter { name, kind } => {
                    let part = parts_iter.next()?;
                    let value = match kind {
                        Kind::Number => Value::Number(part.parse().ok()?),
                        Kind::Slug if part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') => Value::Text(part.to_string()),
                        Kind::Slug => return None,
                        Kind::Text => Value::Text(part.to_string()),
                    };
                    parameters.insert(name.clone(), value);
                }
            }
        }
        parts_iter.next().is_none().then_some(parameters)
    }
    fn dispatch(&self, request: &Request) -> (Option<&'static str>, Response) {
        let parts: Vec<&str> = request.path.split('/').filter(|p| !p.is_empty()).collect();
        if request.path.len() > 1 && request.path.ends_with('/') {
            return (None, Response { status: 301, headers: vec![("Location".into(), request.path.trim_end_matches('/').to_string())], body: String::new() });
        }
        let mut allowed = Vec::new();
        for route in &self.routes {
            if let Some(parameters) = Self::matches(&route.pattern, &parts) {
                if route.method == request.method {
                    return (Some(route.name), (route.handler)(request, &parameters));
                }
                allowed.push(route.method);
            }
        }
        if allowed.is_empty() {
            (None, Response { status: 404, headers: Vec::new(), body: format!("nothing at {}", request.path) })
        } else {
            allowed.sort_unstable();
            allowed.dedup();
            (None, Response { status: 405, headers: vec![("Allow".into(), allowed.join(", "))], body: String::new() })
        }
    }
}
impl Request {
    fn parse(raw: &str) -> Result<Request, String> {
        let mut lines = raw.lines();
        let first = lines.next().ok_or("empty request")?;
        let mut words = first.split_whitespace();
        let (method, target) = (words.next().ok_or("no method")?, words.next().ok_or("no target")?);
        if !words.next().is_some_and(|v| v.starts_with("HTTP/1.")) {
            return Err(format!("unsupported version in {first:?}"));
        }
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let mut request = Request { method: method.to_ascii_uppercase(), path: path.to_string(), ..Default::default() };
        for pair in query.split('&').filter(|p| !p.is_empty()) {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            request.query.insert(key.to_string(), value.replace('+', " "));
        }
        for line in lines.take_while(|l| !l.is_empty()) {
            let (name, value) = line.split_once(':').ok_or_else(|| format!("malformed header {line:?}"))?;
            request.headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
        }
        if let Some(cookies) = request.headers.get("cookie") {
            request.cookies = cookies.split(';').filter_map(|c| c.trim().split_once('=')).map(|(k, v)| (k.to_string(), v.trim_matches('"').to_string())).collect();
        }
        Ok(request)
    }
}
fn http_date(seconds: u64) -> String {
    let days = seconds / 86_400;
    let (mut year, mut day) = (1970u64, days);
    loop {
        let length = if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) { 366 } else { 365 };
        if day < length {
            break;
        }
        day -= length;
        year += 1;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let lengths = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let month = lengths.iter().position(|l| if day < *l { true } else { day -= l; false }).unwrap_or(11);
    format!("{}, {:02} {} {year} {:02}:{:02}:{:02} GMT", ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][(days % 7) as usize], day + 1, ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][month], seconds / 3600 % 24, seconds / 60 % 60, seconds % 60)
}

pub fn run(x: i32) -> String {
    let stamp = 1_700_000_000 + x as u64 * 86_399;
    let mut router = Router { routes: Vec::new() };
    router
        .add("GET", "/", "home", move |request, _| Response { status: 200, headers: vec![("Date".into(), http_date(stamp))], body: format!("welcome {}", request.cookies.get("user").map_or("guest", String::as_str)) })
        .add("GET", "/users/{id:int}", "user", |_, p| Response { status: 200, headers: Vec::new(), body: format!("user {:?}", p.get("id")) })
        .add("POST", "/users/{id:int}", "user-update", |request, p| Response { status: 200, headers: Vec::new(), body: format!("updated {:?} with {:?}", p["id"], request.query) })
        .add("GET", "/users/{id:int}/posts/{slug:slug}", "post", |_, p| Response { status: 200, headers: vec![("X-Params".into(), p.len().to_string())], body: format!("{p:?}") })
        .add("GET", "/blog/{year:int}/{title}", "blog", |request, p| match (&p["year"], request.query.get("lang")) {
            (Value::Number(year), Some(lang)) if *year >= 2000 => Response { status: 200, headers: vec![("Content-Language".into(), lang.clone())], body: format!("{year}: {:?}", p["title"]) },
            (Value::Number(year), None) if *year >= 2000 => Response { status: 200, headers: Vec::new(), body: format!("{year}") },
            _ => Response { status: 400, headers: Vec::new(), body: "before the blog existed".into() },
        })
        .add("GET", "/static/*path", "static", |_, p| Response { status: 200, headers: vec![("Cache-Control".into(), "max-age=3600".into())], body: format!("{:?}", p.get("path")) })
        .add("DELETE", "/users/{id:int}", "user-delete", |_, _| Response { status: 200, headers: Vec::new(), body: "deleted".into() });
    let requests = [
        "GET / HTTP/1.1\nHost: example.org\nCookie: session=abc123; user=\"Zoë\"; theme=dark\n\nbody",
        "GET /users/42 HTTP/1.1\nAccept: */*\n",
        "POST /users/7?name=Ada+Lovelace&role=admin&flag HTTP/1.1\nContent-Type: text/plain\n",
        "GET /users/abc HTTP/1.1\n",
        "PUT /users/42 HTTP/1.1\n",
        "GET /users/42/posts/hello-world-2 HTTP/1.1\n",
        "GET /users/42/posts/Hello_World HTTP/1.1\n",
        "GET /blog/2024/Größe%20und%20Maß?lang=de HTTP/1.1\n",
        "GET /blog/1999/old HTTP/1.1\n",
        "GET /static/css/site.min.css HTTP/1.1\n",
        "GET /static HTTP/1.1\n",
        "GET /USERS/18446744073709551615 HTTP/1.1\n",
        "GET /users/18446744073709551616 HTTP/1.1\n",
        "GET /users/42/ HTTP/1.1\n",
        "get /users/1 HTTP/1.0\n",
        "GET /nowhere HTTP/1.1\nBroken header line\n",
        "GET /nowhere HTTP/2\n",
        "",
        "GET",
    ];
    let raw = requests[x.rem_euclid(requests.len() as i32) as usize];
    match Request::parse(raw) {
        Err(error) => format!("400: {error}"),
        Ok(request) => {
            let (name, response) = router.dispatch(&request);
            let mut headers: Vec<_> = request.headers.iter().collect();
            headers.sort();
            format!("route {name:?} for {} {} {:?} {headers:?}\n{response}", request.method, request.path, request.query)
        }
    }
}
