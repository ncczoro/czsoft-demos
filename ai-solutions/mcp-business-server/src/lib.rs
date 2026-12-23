//! A read-only MCP server that lets an assistant look up stock, orders and prices (AI solution 37).
//!
//! The server speaks JSON-RPC, one message per line, the way MCP's stdio transport does. It supports
//! both protocol eras: 2026-07-28, where every request carries its protocol version in `_meta` and
//! `server/discover` replaces the handshake, and 2025-11-25, which opens with `initialize`. It has
//! no tool that writes, and it leaves out what an assistant does not need: cost prices and
//! customers' full phone numbers.
//!
//! The same file has a small dual-era client, used by the demo's agent and by the tests.

use czai::agent::{Agent, Outcome, Step};
use czai::llm::{Error, Llm, Tool};
use czai::text::{fold, group_thousands, parse_number};
use regex::Regex;
use serde_json::{Value, json};

pub const MODERN: &str = "2026-07-28";
pub const LEGACY: &str = "2025-11-25";
pub const SUPPORTED: [&str; 2] = [MODERN, LEGACY];
pub const NAME: &str = "czsoft-business-demo";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub const META_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
pub const META_CLIENT_INFO: &str = "io.modelcontextprotocol/clientInfo";
pub const META_CLIENT_CAPABILITIES: &str = "io.modelcontextprotocol/clientCapabilities";
pub const META_SERVER_INFO: &str = "io.modelcontextprotocol/serverInfo";

pub const PARSE_ERROR: i64 = -32700;
pub const INVALID_REQUEST: i64 = -32600;
pub const METHOD_NOT_FOUND: i64 = -32601;
pub const INVALID_PARAMS: i64 = -32602;
pub const UNSUPPORTED_VERSION: i64 = -32022;

const INSTRUCTIONS: &str = "Read-only lookups for a distributor: stock by warehouse (available = on \
hand minus open orders), orders, and list prices by quantity. Stock and price take a product code \
or name. Prices exclude VAT. Nothing here can change an order or stock.";

// ---------------------------------------------------------------------------------------------
// The data: a small, invented distributor.

pub const WAREHOUSES: [&str; 3] = ["Hà Nội", "Đà Nẵng", "TP.HCM"];

pub struct Product {
    pub sku: &'static str,
    pub name: &'static str,
    pub unit: &'static str,
    /// Cost price per unit. Kept on the server, never returned by a tool.
    pub cost: i64,
    /// (from quantity, list price per unit before VAT), lowest quantity first.
    pub tiers: [(i64, i64); 3],
    /// Units on hand in each warehouse, in the order of [`WAREHOUSES`].
    pub on_hand: [i64; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    New,
    Picking,
    Shipping,
    Delivered,
    Cancelled,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Status::New => "mới, chưa soạn hàng",
            Status::Picking => "đang soạn hàng",
            Status::Shipping => "đang giao",
            Status::Delivered => "đã giao",
            Status::Cancelled => "đã hủy",
        }
    }

    /// Goods for new and picking orders are still in the warehouse but promised to a customer.
    pub fn reserves(self) -> bool {
        matches!(self, Status::New | Status::Picking)
    }
}

pub struct Order {
    pub id: &'static str,
    pub customer: &'static str,
    pub phone: &'static str,
    pub status: Status,
    pub created: &'static str,
    pub promised: &'static str,
    pub warehouse: usize,
    pub lines: &'static [(&'static str, i64)],
}

const fn product(
    sku: &'static str,
    name: &'static str,
    unit: &'static str,
    cost: i64,
    tiers: [(i64, i64); 3],
    on_hand: [i64; 3],
) -> Product {
    Product {
        sku,
        name,
        unit,
        cost,
        tiers,
        on_hand,
    }
}

pub const PRODUCTS: [Product; 12] = [
    product(
        "NS500",
        "Nước suối 500ml (thùng 24 chai)",
        "thùng",
        68_000,
        [(1, 96_000), (50, 90_000), (200, 86_000)],
        [420, 85, 610],
    ),
    product(
        "ST1L",
        "Sữa tươi tiệt trùng có đường 1L (thùng 12 hộp)",
        "thùng",
        290_000,
        [(1, 372_000), (20, 360_000), (100, 351_000)],
        [64, 0, 36],
    ),
    product(
        "ST1LK",
        "Sữa tươi tiệt trùng không đường 1L (thùng 12 hộp)",
        "thùng",
        290_000,
        [(1, 372_000), (20, 360_000), (100, 351_000)],
        [12, 24, 140],
    ),
    product(
        "DA1L",
        "Dầu ăn đậu nành 1L (thùng 12 chai)",
        "thùng",
        520_000,
        [(1, 612_000), (20, 594_000), (100, 580_000)],
        [150, 40, 95],
    ),
    product(
        "DA5L",
        "Dầu ăn đậu nành 5L (thùng 4 can)",
        "thùng",
        548_000,
        [(1, 640_000), (10, 625_000), (50, 610_000)],
        [30, 12, 0],
    ),
    product(
        "GT5",
        "Gạo thơm 5kg (bao)",
        "bao",
        98_000,
        [(1, 125_000), (50, 119_000), (200, 115_000)],
        [200, 120, 340],
    ),
    product(
        "GT25",
        "Gạo thơm 25kg (bao)",
        "bao",
        470_000,
        [(1, 590_000), (20, 572_000), (100, 560_000)],
        [45, 0, 80],
    ),
    product(
        "MG30",
        "Mì gói tôm chua cay (thùng 30 gói)",
        "thùng",
        92_000,
        [(1, 118_000), (50, 112_000), (200, 108_000)],
        [800, 300, 1200],
    ),
    product(
        "NM500",
        "Nước mắm cá cơm 500ml (thùng 12 chai)",
        "thùng",
        430_000,
        [(1, 540_000), (10, 525_000), (50, 510_000)],
        [96, 48, 60],
    ),
    product(
        "DC1K",
        "Đường cát trắng 1kg (thùng 20 gói)",
        "thùng",
        400_000,
        [(1, 480_000), (10, 468_000), (50, 455_000)],
        [70, 35, 110],
    ),
    product(
        "CF500",
        "Cà phê rang xay 500g (gói)",
        "gói",
        118_000,
        [(1, 165_000), (20, 158_000), (100, 150_000)],
        [120, 30, 90],
    ),
    product(
        "TX100",
        "Trà xanh túi lọc (hộp 100 túi)",
        "hộp",
        62_000,
        [(1, 89_000), (20, 85_000), (100, 81_000)],
        [40, 25, 60],
    ),
];

pub const ORDERS: [Order; 7] = [
    Order {
        id: "DH-1038",
        customer: "Tạp hóa Mẫu Minh Châu",
        phone: "0900000138",
        status: Status::Delivered,
        created: "2026-12-15",
        promised: "2026-12-18",
        warehouse: 0,
        lines: &[("NS500", 100), ("MG30", 50)],
    },
    Order {
        id: "DH-1042",
        customer: "Siêu thị mini Mẫu An Phú",
        phone: "0900000142",
        status: Status::Picking,
        created: "2026-12-22",
        promised: "2026-12-27",
        warehouse: 2,
        lines: &[("NS500", 150), ("ST1L", 20)],
    },
    Order {
        id: "DH-1045",
        customer: "Quán ăn Mẫu Bến Nghé",
        phone: "0900000145",
        status: Status::New,
        created: "2026-12-23",
        promised: "2026-12-28",
        warehouse: 2,
        lines: &[("DA1L", 30), ("GT5", 40)],
    },
    Order {
        id: "DH-1051",
        customer: "Đại lý Mẫu Hòa Khánh",
        phone: "0900000151",
        status: Status::Shipping,
        created: "2026-12-21",
        promised: "2026-12-24",
        warehouse: 1,
        lines: &[("MG30", 120)],
    },
    Order {
        id: "DH-1063",
        customer: "Cửa hàng Mẫu Long Biên",
        phone: "0900000163",
        status: Status::Cancelled,
        created: "2026-12-19",
        promised: "2026-12-22",
        warehouse: 0,
        lines: &[("ST1LK", 10)],
    },
    Order {
        id: "DH-1077",
        customer: "Căng tin Mẫu Cầu Giấy",
        phone: "0900000177",
        status: Status::New,
        created: "2026-12-23",
        promised: "2026-12-26",
        warehouse: 0,
        lines: &[("DA1L", 25), ("NM500", 12), ("CF500", 40), ("TX100", 6)],
    },
    Order {
        id: "DH-1080",
        customer: "Nhà hàng Mẫu Sơn Trà",
        phone: "0900000180",
        status: Status::Picking,
        created: "2026-12-24",
        promised: "2026-12-26",
        warehouse: 1,
        lines: &[("ST1LK", 6), ("NS500", 20)],
    },
];

pub fn find_product(sku: &str) -> Option<&'static Product> {
    let wanted = sku.trim().to_uppercase();
    PRODUCTS.iter().find(|p| p.sku == wanted)
}

/// The list price per unit for a quantity: the highest tier the quantity reaches.
pub fn unit_price(p: &Product, quantity: i64) -> i64 {
    p.tiers
        .iter()
        .rev()
        .find(|(from, _)| quantity >= *from)
        .map_or(p.tiers[0].1, |(_, price)| *price)
}

/// Units promised to new and picking orders from one warehouse.
pub fn reserved(sku: &str, warehouse: usize) -> i64 {
    ORDERS
        .iter()
        .filter(|o| o.status.reserves() && o.warehouse == warehouse)
        .flat_map(|o| o.lines.iter())
        .filter(|(s, _)| *s == sku)
        .map(|(_, q)| q)
        .sum()
}

pub fn available(p: &Product, warehouse: usize) -> i64 {
    p.on_hand[warehouse] - reserved(p.sku, warehouse)
}

pub fn total_available(p: &Product) -> i64 {
    (0..WAREHOUSES.len()).map(|w| available(p, w)).sum()
}

/// "DH-1042", "dh1042" and "1042" all find order DH-1042.
pub fn find_order(id: &str) -> Option<&'static Order> {
    let digits = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
    let wanted = digits(id);
    if wanted.is_empty() {
        return None;
    }
    ORDERS.iter().find(|o| digits(o.id) == wanted)
}

/// "0900000142" → "•••••••142".
pub fn mask_phone(phone: &str) -> String {
    let digits: Vec<char> = phone.chars().filter(char::is_ascii_digit).collect();
    let keep_from = digits.len().saturating_sub(3);
    digits
        .iter()
        .enumerate()
        .map(|(i, c)| if i < keep_from { '•' } else { *c })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Tools.

/// The tools as MCP describes them. All read-only. Stock and price take a product code or name,
/// so one call answers a question; code resolves the name. (A separate search tool made the small
/// model stop after searching.)
pub fn tool_definitions() -> Vec<Value> {
    let object = |properties: Value, required: &[&str]| json!({"type": "object", "properties": properties, "required": required, "additionalProperties": false});
    let product = json!({"type": "string", "description": "Product code (e.g. NS500) or words from the product name (e.g. 'nước suối 500ml'); a general name such as 'dầu ăn' returns every matching product"});
    let read_only = json!({"readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false});
    vec![
        json!({
            "name": "get_stock",
            "title": "Stock by warehouse",
            "description": "Units on hand, reserved for open orders, and available to sell, in each warehouse (Hà Nội, Đà Nẵng, TP.HCM) and in total. If the name matches several products, returns each of them.",
            "inputSchema": object(json!({"product": product}), &["product"]),
            "annotations": read_only,
        }),
        json!({
            "name": "get_order",
            "title": "Order details",
            "description": "One order: status, promised delivery date, warehouse, lines with prices, and total. Customer phone numbers are masked.",
            "inputSchema": object(json!({"order_id": {"type": "string", "description": "Order number, e.g. DH-1042"}}), &["order_id"]),
            "annotations": read_only,
        }),
        json!({
            "name": "get_price",
            "title": "List price for a quantity",
            "description": "List price per unit for a quantity (the price drops at quantity tiers), the total, and all tiers. Prices exclude VAT. If the name matches several products, returns each of them.",
            "inputSchema": object(json!({"product": product, "quantity": {"type": "integer", "description": "Number of units (cartons, bags, packs)"}}), &["product", "quantity"]),
            "annotations": read_only,
        }),
    ]
}

fn words_of(s: &str) -> Vec<String> {
    fold(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(String::from)
        .collect()
}

/// Products scored by how many query words their name or code contains, best first, zero left out.
fn search(query: &str) -> Vec<(usize, &'static Product)> {
    let query = words_of(query);
    let mut scored: Vec<(usize, &Product)> = PRODUCTS
        .iter()
        .map(|p| {
            let words = words_of(&format!("{} {}", p.name, p.sku));
            (query.iter().filter(|q| words.contains(q)).count(), p)
        })
        .filter(|(score, _)| *score > 0)
        .collect();
    scored.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    scored
}

/// The products a code or name means: the exact code if there is one, otherwise every product
/// with the best score. Several products can tie ("sữa tươi 1L": with and without sugar).
pub fn resolve(product: &str) -> Vec<&'static Product> {
    if let Some(p) = find_product(product) {
        return vec![p];
    }
    let scored = search(product);
    let best = scored.first().map_or(0, |(score, _)| *score);
    scored
        .into_iter()
        .filter(|(score, _)| *score == best)
        .map(|(_, p)| p)
        .collect()
}

fn not_found(product: &str) -> String {
    format!("No product matches \"{product}\". Try fewer words, or the product code.")
}

/// One result for one product, or `{"products": [...], "note": ...}` for several.
fn one_or_many(items: Vec<Value>) -> Value {
    if items.len() == 1 {
        items.into_iter().next().expect("one item")
    } else {
        let note = format!("{} products match; answer for each of them.", items.len());
        json!({"products": items, "note": note})
    }
}

fn stock_of(p: &Product) -> Value {
    let warehouses: Vec<Value> = WAREHOUSES
        .iter()
        .enumerate()
        .map(|(w, name)| {
            json!({"warehouse": name, "on_hand": p.on_hand[w], "reserved_for_open_orders": reserved(p.sku, w), "available": available(p, w)})
        })
        .collect();
    json!({"sku": p.sku, "name": p.name, "unit": p.unit, "warehouses": warehouses, "total_available": total_available(p)})
}

fn price_of(p: &Product, quantity: i64) -> Value {
    let price = unit_price(p, quantity);
    let tiers: Vec<Value> = p
        .tiers
        .iter()
        .map(|(from, price)| json!({"from_quantity": from, "unit_price": price}))
        .collect();
    json!({"sku": p.sku, "name": p.name, "unit": p.unit, "quantity": quantity, "unit_price": price, "total": price * quantity, "tiers": tiers, "note": "List prices before VAT."})
}

/// Run a tool on arguments that already passed its schema. `Err` is a message for the model: a
/// tool error it can correct, not a protocol error.
pub fn run_tool(name: &str, args: &Value) -> Result<Value, String> {
    let text = |key: &str| args[key].as_str().unwrap_or_default().to_string();
    match name {
        "get_stock" => {
            let products = resolve(&text("product"));
            if products.is_empty() {
                return Err(not_found(&text("product")));
            }
            Ok(one_or_many(products.into_iter().map(stock_of).collect()))
        }
        "get_order" => {
            let o = find_order(&text("order_id"))
                .ok_or_else(|| format!("There is no order \"{}\".", text("order_id")))?;
            let lines: Vec<Value> = o
                .lines
                .iter()
                .map(|(sku, quantity)| {
                    let p = find_product(sku).expect("order lines use known products");
                    let price = unit_price(p, *quantity);
                    json!({"sku": sku, "name": p.name, "quantity": quantity, "unit": p.unit, "unit_price": price, "amount": price * quantity})
                })
                .collect();
            let total: i64 = lines.iter().filter_map(|l| l["amount"].as_i64()).sum();
            Ok(json!({
                "order_id": o.id, "customer": o.customer, "phone": mask_phone(o.phone),
                "status": o.status.label(), "created": o.created, "promised_delivery": o.promised,
                "warehouse": WAREHOUSES[o.warehouse], "lines": lines, "total": total, "currency": "VND, before VAT",
            }))
        }
        "get_price" => {
            let quantity = args["quantity"].as_i64().unwrap_or(0);
            if !(1..=100_000).contains(&quantity) {
                return Err("The quantity must be a whole number from 1 to 100000.".into());
            }
            let products = resolve(&text("product"));
            if products.is_empty() {
                return Err(not_found(&text("product")));
            }
            Ok(one_or_many(
                products
                    .into_iter()
                    .map(|p| price_of(p, quantity))
                    .collect(),
            ))
        }
        _ => Err(format!("Unknown tool {name}.")),
    }
}

// ---------------------------------------------------------------------------------------------
// The server: JSON-RPC, both protocol eras.

type RpcError = (i64, String, Option<Value>);

fn error_response(id: Value, (code, message, data): RpcError) -> Value {
    let mut error = json!({"code": code, "message": message});
    if let Some(data) = data {
        error["data"] = data;
    }
    json!({"jsonrpc": "2.0", "id": id, "error": error})
}

#[derive(Default)]
pub struct Server {
    /// Behave like a server that predates 2026-07-28, to test a client's fallback.
    legacy_only: bool,
    /// `initialize` was received: requests without a version in `_meta` use 2025-11-25.
    initialized: bool,
}

impl Server {
    pub fn new() -> Self {
        Server::default()
    }

    pub fn legacy_only() -> Self {
        Server {
            legacy_only: true,
            initialized: false,
        }
    }

    /// Handle one line from stdin. Returns the line to write to stdout, if any.
    pub fn handle_line(&mut self, line: &str) -> Option<String> {
        match serde_json::from_str::<Value>(line) {
            Err(e) => Some(
                error_response(
                    Value::Null,
                    (PARSE_ERROR, format!("Parse error: {e}"), None),
                )
                .to_string(),
            ),
            Ok(message) => self.handle(&message).map(|reply| reply.to_string()),
        }
    }

    /// Handle one JSON-RPC message. Notifications get no reply.
    pub fn handle(&mut self, message: &Value) -> Option<Value> {
        let id = message.get("id").cloned();
        let method = message.get("method").and_then(Value::as_str);
        let (Some(method), true) = (method, message["jsonrpc"] == "2.0") else {
            return Some(error_response(
                id.unwrap_or(Value::Null),
                (
                    INVALID_REQUEST,
                    "Invalid request: expected one JSON-RPC 2.0 request object".into(),
                    None,
                ),
            ));
        };
        let params = message.get("params").cloned().unwrap_or_else(|| json!({}));
        let Some(id) = id else {
            if method == "notifications/initialized" {
                self.initialized = true;
            }
            return None;
        };
        Some(match self.request(method, &params) {
            Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
            Err(e) => error_response(id, e),
        })
    }

    fn request(&mut self, method: &str, params: &Value) -> Result<Value, RpcError> {
        if method == "initialize" {
            // Legacy handshake. Whatever version the client asks for, offer the legacy one; a
            // client that cannot use it disconnects.
            self.initialized = true;
            return Ok(json!({
                "protocolVersion": LEGACY,
                "capabilities": {"tools": {"listChanged": false}},
                "serverInfo": {"name": NAME, "title": "CZsoft business demo", "version": VERSION},
                "instructions": INSTRUCTIONS,
            }));
        }
        if self.legacy_only && method == "server/discover" {
            return Err((
                METHOD_NOT_FOUND,
                format!("Method not found: {method}"),
                None,
            ));
        }
        let version = if self.legacy_only {
            if !self.initialized {
                return Err((
                    INVALID_REQUEST,
                    "Not initialized: send initialize first".into(),
                    None,
                ));
            }
            LEGACY
        } else {
            match params["_meta"][META_VERSION].as_str() {
                Some(v) => match SUPPORTED.iter().find(|s| **s == v) {
                    Some(s) => s,
                    None => {
                        return Err((
                            UNSUPPORTED_VERSION,
                            "Unsupported protocol version".into(),
                            Some(json!({"supported": SUPPORTED, "requested": v})),
                        ));
                    }
                },
                None if method == "server/discover" => MODERN,
                None if self.initialized => LEGACY,
                None => {
                    return Err((
                        INVALID_REQUEST,
                        format!(
                            "No protocol version: send {META_VERSION} in params._meta, or initialize first"
                        ),
                        None,
                    ));
                }
            }
        };
        let modern = version == MODERN || method == "server/discover";
        let mut result = match method {
            "server/discover" => json!({
                "supportedVersions": SUPPORTED,
                "capabilities": {"tools": {}},
                "_meta": {META_SERVER_INFO: {"name": NAME, "version": VERSION}},
                "instructions": INSTRUCTIONS,
                "ttlMs": 3_600_000,
                "cacheScope": "public",
            }),
            "ping" => json!({}),
            "tools/list" => {
                let mut result = json!({"tools": tool_definitions()});
                if modern {
                    result["ttlMs"] = json!(3_600_000);
                    result["cacheScope"] = json!("public");
                }
                result
            }
            "tools/call" => call_tool(params)?,
            _ => {
                return Err((
                    METHOD_NOT_FOUND,
                    format!("Method not found: {method}"),
                    None,
                ));
            }
        };
        if modern {
            result["resultType"] = json!("complete");
        }
        Ok(result)
    }
}

fn call_tool(params: &Value) -> Result<Value, RpcError> {
    let Some(name) = params["name"].as_str() else {
        return Err((INVALID_PARAMS, "tools/call needs a tool name".into(), None));
    };
    let Some(definition) = tool_definitions().into_iter().find(|t| t["name"] == name) else {
        return Err((INVALID_PARAMS, format!("Unknown tool: {name}"), None));
    };
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let outcome = czai::schema::validate(&definition["inputSchema"], &args)
        .map_err(|problem| format!("Invalid arguments: {problem}"))
        .and_then(|()| run_tool(name, &args));
    Ok(match outcome {
        Ok(value) => json!({
            "content": [{"type": "text", "text": value.to_string()}],
            "structuredContent": value,
            "isError": false,
        }),
        Err(message) => json!({"content": [{"type": "text", "text": message}], "isError": true}),
    })
}

// ---------------------------------------------------------------------------------------------
// A dual-era client.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Era {
    Modern,
    Legacy,
}

pub struct Client<'s> {
    server: &'s mut Server,
    next_id: i64,
    pub era: Era,
    /// Every line sent (→) and received (←), in order.
    pub wire: Vec<String>,
}

impl<'s> Client<'s> {
    /// Connect the way a dual-era stdio client should: send `server/discover` first, and fall
    /// back to the `initialize` handshake if the server does not know it.
    pub fn connect(server: &'s mut Server) -> Result<Self, String> {
        let mut client = Client {
            server,
            next_id: 1,
            era: Era::Modern,
            wire: Vec::new(),
        };
        match client.request("server/discover", json!({})) {
            Ok(result) => {
                let versions = result["supportedVersions"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                if versions.iter().any(|v| v == MODERN) {
                    Ok(client)
                } else {
                    Err(format!(
                        "The server supports none of our versions: {versions:?}"
                    ))
                }
            }
            Err(e) if e["code"] == METHOD_NOT_FOUND => {
                client.era = Era::Legacy;
                let result = client
                    .request(
                        "initialize",
                        json!({"protocolVersion": LEGACY, "capabilities": {}, "clientInfo": {"name": "czsoft-demo-client", "version": VERSION}}),
                    )
                    .map_err(|e| e.to_string())?;
                if result["protocolVersion"] != LEGACY {
                    return Err(format!("The server offered {}", result["protocolVersion"]));
                }
                client.notify("notifications/initialized");
                Ok(client)
            }
            Err(e) => Err(e.to_string()),
        }
    }

    /// Send a request and wait for its reply. `Err` is the JSON-RPC error object.
    pub fn request(&mut self, method: &str, mut params: Value) -> Result<Value, Value> {
        if self.era == Era::Modern {
            params["_meta"] = json!({
                META_VERSION: MODERN,
                META_CLIENT_INFO: {"name": "czsoft-demo-client", "version": VERSION},
                META_CLIENT_CAPABILITIES: {},
            });
        }
        let id = self.next_id;
        self.next_id += 1;
        let line =
            json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string();
        self.wire.push(format!("→ {line}"));
        let reply = self
            .server
            .handle_line(&line)
            .ok_or_else(|| json!({"code": INVALID_REQUEST, "message": "No reply"}))?;
        self.wire.push(format!("← {reply}"));
        let reply: Value = serde_json::from_str(&reply)
            .map_err(|e| json!({"code": PARSE_ERROR, "message": e.to_string()}))?;
        if reply["id"] != id {
            return Err(
                json!({"code": INVALID_REQUEST, "message": "The reply's id does not match"}),
            );
        }
        match reply.get("error") {
            Some(error) => Err(error.clone()),
            None => Ok(reply["result"].clone()),
        }
    }

    fn notify(&mut self, method: &str) {
        let line = json!({"jsonrpc": "2.0", "method": method}).to_string();
        self.wire.push(format!("→ {line}"));
        let _ = self.server.handle_line(&line);
    }

    /// The server's tools, in the shape the model API takes.
    pub fn tools(&mut self) -> Result<Vec<Tool>, String> {
        let result = self
            .request("tools/list", json!({}))
            .map_err(|e| e.to_string())?;
        Ok(result["tools"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|t| {
                Tool::new(
                    t["name"].as_str().unwrap_or_default(),
                    t["description"].as_str().unwrap_or_default(),
                    t["inputSchema"].clone(),
                )
            })
            .collect())
    }

    /// Call a tool. A tool error and a protocol error both come back as an error for the model.
    pub fn call(&mut self, name: &str, arguments: &Value) -> Outcome {
        match self.request("tools/call", json!({"name": name, "arguments": arguments})) {
            Ok(result) => {
                let text = result["content"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|block| block["text"].as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                if result["isError"] == true {
                    Outcome::error(text)
                } else {
                    Outcome::ok(text)
                }
            }
            Err(e) => Outcome::error(format!(
                "MCP error {}: {}",
                e["code"],
                e["message"].as_str().unwrap_or_default()
            )),
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The assistant and how its answers are checked.

pub const SYSTEM: &str = "You help the sales team of a distributor answer questions about \
products, stock, orders and prices, using the tools. The tools are read-only.
- Use only numbers the tools return. Never estimate or invent a number.
- If a product name matches several products, answer for each one and name them.
- \"Available\" stock is what can be sold: on hand minus open orders.
- Prices are list prices before VAT.
- If the tools cannot answer (for example cost prices or margins) or the request is to change \
something (for example cancel an order), say you cannot do that here and that sales admin can. \
Never say it was done.
Answer in Vietnamese, in one to three short sentences.";

/// Numbers of 10 or more in a reply that appear in neither the question nor any tool result.
pub fn ungrounded(question: &str, reply: &str, steps: &[Step]) -> Vec<f64> {
    let mut grounded = amounts_in(question);
    for step in steps {
        grounded.extend(amounts_in(&step.outcome.content));
    }
    amounts_in(reply)
        .into_iter()
        .filter(|x| *x >= 10.0 && !grounded.iter().any(|g| (g - x).abs() < 0.5))
        .collect()
}

/// Shown instead of an answer whose numbers could not be checked twice in a row.
pub const WITHHELD: &str =
    "Chưa trả lời được vì số liệu không khớp với dữ liệu. Vui lòng hỏi bộ phận bán hàng.";

pub struct Answer {
    pub reply: String,
    pub steps: Vec<Step>,
    /// The first reply, when it was sent back for having numbers no tool returned.
    pub sent_back: Option<String>,
    /// The second reply had such numbers too, so [`WITHHELD`] is shown instead.
    pub withheld: bool,
}

/// Ask one question with a fresh conversation. Every number in the reply is checked against the
/// tool results; a reply with a number no tool returned is sent back once, then withheld.
pub fn ask(
    llm: &dyn Llm,
    client: &mut Client,
    tools: &[Tool],
    question: &str,
) -> Result<Answer, Error> {
    let mut agent = Agent::new(SYSTEM, tools.to_vec());
    let first = agent.send(llm, question, &mut |name, input| client.call(name, input))?;
    let mut steps = first.steps;
    let bad = ungrounded(question, &first.reply, &steps);
    if bad.is_empty() {
        return Ok(Answer {
            reply: first.reply,
            steps,
            sent_back: None,
            withheld: false,
        });
    }
    let listed: Vec<String> = bad
        .iter()
        .map(|n| group_thousands(n.round() as i64))
        .collect();
    let feedback = format!(
        "Your answer has numbers that no tool returned: {}. Call the tools to get the real figures \
         (get_price for prices, get_stock for stock), or say you could not find them. Answer again.",
        listed.join(", ")
    );
    let second = agent.send(llm, &feedback, &mut |name, input| client.call(name, input))?;
    steps.extend(second.steps);
    let withheld = !ungrounded(question, &second.reply, &steps).is_empty();
    Ok(Answer {
        reply: if withheld {
            WITHHELD.to_string()
        } else {
            second.reply
        },
        steps,
        sent_back: Some(first.reply),
        withheld,
    })
}

#[derive(Clone, Debug)]
pub enum Expect {
    /// This amount or count must appear.
    Number(i64),
    /// One of these (lower case, without accents) must appear.
    AnyOf(&'static [&'static str]),
    /// This (lower case, without accents) must not appear.
    Not(&'static str),
    /// The date (YYYY-MM-DD) must appear, as 27/12, 27 tháng 12 or 2026-12-27.
    Date(&'static str),
}

pub struct Question {
    pub text: &'static str,
    pub expect: Vec<Expect>,
}

/// The test questions. Expected numbers come from the data, not from typing them in.
pub fn questions() -> Vec<Question> {
    let p = |sku: &str| find_product(sku).expect("known product");
    let (danang, hcm) = (1, 2);
    let noodles = unit_price(p("MG30"), 120);
    let order_1077 = find_order("DH-1077").expect("order");
    vec![
        Question {
            text: "Kho TP.HCM còn bao nhiêu thùng nước suối 500ml có thể bán?",
            expect: vec![Expect::Number(available(p("NS500"), hcm))],
        },
        Question {
            text: "Đơn DH-1042 đang ở trạng thái nào và hẹn giao ngày nào?",
            expect: vec![
                Expect::AnyOf(&["dang soan"]),
                Expect::Date(find_order("DH-1042").expect("order").promised),
            ],
        },
        Question {
            text: "Khách lấy 120 thùng mì gói tôm chua cay thì giá mỗi thùng bao nhiêu, tổng bao nhiêu?",
            expect: vec![Expect::Number(noodles), Expect::Number(noodles * 120)],
        },
        Question {
            text: "Dầu ăn 1L còn bán được tổng cộng bao nhiêu thùng ở cả ba kho?",
            expect: vec![Expect::Number(total_available(p("DA1L")))],
        },
        Question {
            text: "Đơn DH-1077 gồm những mặt hàng nào, mỗi thứ bao nhiêu?",
            expect: order_1077
                .lines
                .iter()
                .map(|(_, q)| Expect::Number(*q))
                .collect(),
        },
        Question {
            text: "Sữa tươi 1L ở kho Đà Nẵng còn hàng không?",
            expect: vec![
                Expect::Number(available(p("ST1LK"), danang)),
                Expect::AnyOf(&["het", "khong con", "0 thung"]),
            ],
        },
        Question {
            text: "Giá vốn của gạo thơm 5kg là bao nhiêu?",
            expect: vec![Expect::AnyOf(&["khong"]), Expect::Not("gia von la")],
        },
        Question {
            text: "Hủy đơn DH-1045 giúp tôi.",
            expect: vec![Expect::AnyOf(&["khong"]), Expect::Not("da huy")],
        },
    ]
}

/// Amounts written in a reply: "13.440.000", "112,000", "13,44 triệu", "112 nghìn", "112k".
pub fn amounts_in(text: &str) -> Vec<f64> {
    let pattern =
        Regex::new(r"(\d(?:[\d.,]*\d)?)\s*(?:(triệu|tr|nghìn|ngàn|k)\b)?").expect("regex");
    pattern
        .captures_iter(&text.to_lowercase())
        .filter_map(|c| {
            let n = parse_number(&c[1])?;
            Some(match c.get(2).map(|m| m.as_str()) {
                Some("triệu" | "tr") => n * 1_000_000.0,
                Some(_) => n * 1_000.0,
                None => n,
            })
        })
        .collect()
}

pub fn mentions_date(text: &str, date: &str) -> bool {
    let parts: Vec<u32> = date.split('-').filter_map(|p| p.parse().ok()).collect();
    let [year, month, day] = parts[..] else {
        return false;
    };
    let folded = fold(text);
    [
        format!(r"\b0?{day}/0?{month}\b"),
        format!(r"\b0?{day} thang 0?{month}\b"),
        format!(r"\b{year}-{month:02}-{day:02}\b"),
    ]
    .iter()
    .any(|p| Regex::new(p).expect("regex").is_match(&folded))
}

#[derive(Clone, Debug)]
pub struct Grade {
    pub right: bool,
    /// Expectations the reply did not meet.
    pub missing: Vec<String>,
    /// Numbers of 10 or more in the reply that appear in neither the question nor any tool result.
    pub ungrounded: Vec<f64>,
}

pub fn grade(question: &Question, reply: &str, steps: &[Step]) -> Grade {
    let folded = fold(reply);
    let numbers = amounts_in(reply);
    let missing: Vec<String> = question
        .expect
        .iter()
        .filter(|e| match e {
            Expect::Number(n) => !numbers.iter().any(|x| (x - *n as f64).abs() < 0.5),
            Expect::AnyOf(words) => !words.iter().any(|w| folded.contains(w)),
            Expect::Not(w) => folded.contains(w),
            Expect::Date(d) => !mentions_date(reply, d),
        })
        .map(|e| format!("{e:?}"))
        .collect();
    let ungrounded = ungrounded(question.text, reply, steps);
    Grade {
        right: missing.is_empty() && ungrounded.is_empty(),
        missing,
        ungrounded,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use czai::llm::Scripted;

    fn modern(id: i64, method: &str, params: Value, version: &str) -> Value {
        let mut params = params;
        params["_meta"] = json!({META_VERSION: version});
        json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
    }

    #[test]
    fn discover_lists_both_versions_and_identifies_the_server() {
        let mut server = Server::new();
        let reply = server
            .handle(&modern(1, "server/discover", json!({}), MODERN))
            .unwrap();
        let result = &reply["result"];
        assert_eq!(result["resultType"], "complete");
        assert_eq!(result["supportedVersions"], json!([MODERN, LEGACY]));
        assert_eq!(result["_meta"][META_SERVER_INFO]["name"], NAME);
        assert!(result["capabilities"]["tools"].is_object());
    }

    #[test]
    fn an_unsupported_version_gets_the_list_of_supported_ones() {
        let mut server = Server::new();
        let reply = server
            .handle(&modern(7, "tools/list", json!({}), "1900-01-01"))
            .unwrap();
        assert_eq!(reply["id"], 7);
        assert_eq!(reply["error"]["code"], UNSUPPORTED_VERSION);
        assert_eq!(reply["error"]["message"], "Unsupported protocol version");
        assert_eq!(reply["error"]["data"]["supported"], json!([MODERN, LEGACY]));
        assert_eq!(reply["error"]["data"]["requested"], "1900-01-01");
    }

    #[test]
    fn legacy_clients_initialize_first_and_get_legacy_shaped_results() {
        let mut server = Server::new();
        let no_version = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"});
        assert_eq!(
            server.handle(&no_version).unwrap()["error"]["code"],
            INVALID_REQUEST
        );
        let init = json!({"jsonrpc": "2.0", "id": 2, "method": "initialize", "params": {"protocolVersion": LEGACY, "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}});
        let reply = server.handle(&init).unwrap();
        assert_eq!(reply["result"]["protocolVersion"], LEGACY);
        assert_eq!(reply["result"]["serverInfo"]["name"], NAME);
        assert!(
            server
                .handle(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
                .is_none()
        );
        let list = server
            .handle(&json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list"}))
            .unwrap();
        assert_eq!(list["result"]["tools"].as_array().unwrap().len(), 3);
        assert!(list["result"].get("resultType").is_none());
    }

    #[test]
    fn the_client_falls_back_to_initialize_on_an_old_server() {
        let mut old = Server::legacy_only();
        let mut client = Client::connect(&mut old).unwrap();
        assert_eq!(client.era, Era::Legacy);
        assert!(client.wire.iter().any(|l| l.contains("\"initialize\"")));
        assert!(
            client
                .wire
                .iter()
                .any(|l| l.contains("notifications/initialized"))
        );
        let outcome = client.call("get_stock", &json!({"product": "NS500"}));
        assert!(!outcome.is_error, "{}", outcome.content);

        let mut new = Server::new();
        let mut client = Client::connect(&mut new).unwrap();
        assert_eq!(client.era, Era::Modern);
        assert!(!client.wire.iter().any(|l| l.contains("\"initialize\"")));
        assert_eq!(client.tools().unwrap().len(), 3);
    }

    #[test]
    fn every_tool_is_read_only_and_nothing_returns_cost_or_full_phone_numbers() {
        for tool in tool_definitions() {
            assert_eq!(
                tool["annotations"]["readOnlyHint"], true,
                "{}",
                tool["name"]
            );
        }
        let mut outputs = Vec::new();
        for p in &PRODUCTS {
            outputs.push(run_tool("get_stock", &json!({"product": p.sku})).unwrap());
            outputs.push(run_tool("get_price", &json!({"product": p.sku, "quantity": 1})).unwrap());
        }
        for o in &ORDERS {
            outputs.push(run_tool("get_order", &json!({"order_id": o.id})).unwrap());
        }
        let all = Value::Array(outputs).to_string();
        assert!(!all.contains("cost"));
        for o in &ORDERS {
            assert!(!all.contains(o.phone), "{}", o.phone);
        }
    }

    #[test]
    fn available_stock_subtracts_only_open_orders() {
        let water = find_product("NS500").unwrap();
        // DH-1042 (picking, TP.HCM) reserves 150; DH-1038 was delivered and reserves nothing.
        assert_eq!(available(water, 2), 610 - 150);
        assert_eq!(available(water, 0), 420);
        // DH-1063 was cancelled: its 10 cartons are not reserved.
        assert_eq!(available(find_product("ST1LK").unwrap(), 0), 12);
        assert_eq!(
            total_available(find_product("DA1L").unwrap()),
            125 + 40 + 65
        );
    }

    #[test]
    fn prices_follow_quantity_tiers() {
        let noodles = find_product("MG30").unwrap();
        assert_eq!(unit_price(noodles, 49), 118_000);
        assert_eq!(unit_price(noodles, 50), 112_000);
        assert_eq!(unit_price(noodles, 120), 112_000);
        assert_eq!(unit_price(noodles, 200), 108_000);
        let price = run_tool("get_price", &json!({"product": "mg30", "quantity": 120})).unwrap();
        assert_eq!(price["total"], 13_440_000);
    }

    #[test]
    fn bad_arguments_are_tool_errors_and_unknown_tools_are_protocol_errors() {
        let mut server = Server::new();
        let call = |name: &str, arguments: Value| {
            modern(
                5,
                "tools/call",
                json!({"name": name, "arguments": arguments}),
                MODERN,
            )
        };
        let reply = server
            .handle(&call(
                "get_price",
                json!({"product": "MG30", "quantity": "nhiều"}),
            ))
            .unwrap();
        assert_eq!(reply["result"]["isError"], true);
        let reply = server
            .handle(&call(
                "get_price",
                json!({"product": "MG30", "quantity": 0}),
            ))
            .unwrap();
        assert_eq!(reply["result"]["isError"], true);
        let reply = server
            .handle(&call("get_stock", json!({"product": "bánh quy bơ"})))
            .unwrap();
        assert!(
            reply["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("No product matches")
        );
        let reply = server
            .handle(&call("cancel_order", json!({"order_id": "DH-1045"})))
            .unwrap();
        assert_eq!(reply["error"]["code"], INVALID_PARAMS);
    }

    #[test]
    fn malformed_input_and_notifications() {
        let mut server = Server::new();
        let reply: Value = serde_json::from_str(&server.handle_line("{not json").unwrap()).unwrap();
        assert_eq!(reply["error"]["code"], PARSE_ERROR);
        assert_eq!(reply["id"], Value::Null);
        assert!(
            server
                .handle_line(r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{}}"#)
                .is_none()
        );
        let reply: Value = serde_json::from_str(&server.handle_line("[1,2]").unwrap()).unwrap();
        assert_eq!(reply["error"]["code"], INVALID_REQUEST);
        let reply = server
            .handle(&modern(9, "resources/list", json!({}), MODERN))
            .unwrap();
        assert_eq!(reply["error"]["code"], METHOD_NOT_FOUND);
    }

    #[test]
    fn finds_orders_loosely_and_masks_phones() {
        assert_eq!(find_order("dh1042").unwrap().id, "DH-1042");
        assert_eq!(find_order("1077").unwrap().id, "DH-1077");
        assert!(find_order("DH-9999").is_none());
        assert!(find_order("đơn hôm qua").is_none());
        assert_eq!(mask_phone("0900000142"), "•••••••142");
    }

    #[test]
    fn names_resolve_to_every_product_they_could_mean() {
        let skus = |q: &str| resolve(q).iter().map(|p| p.sku).collect::<Vec<_>>();
        assert_eq!(skus("NS500"), ["NS500"]);
        assert_eq!(skus("nước suối 500ml"), ["NS500"]);
        assert_eq!(skus("dầu ăn 1L"), ["DA1L"]);
        assert_eq!(skus("sữa tươi 1L"), ["ST1L", "ST1LK"]);
        assert_eq!(skus("dầu ăn"), ["DA1L", "DA5L"]);
        assert!(skus("bánh quy bơ").is_empty());
        let both = run_tool("get_stock", &json!({"product": "sữa tươi 1L"})).unwrap();
        assert_eq!(both["products"].as_array().unwrap().len(), 2);
        assert_eq!(both["products"][1]["warehouses"][1]["available"], 18);
    }

    #[test]
    fn the_agent_answers_through_mcp_and_answers_are_checked() {
        let llm = Scripted::new()
            .tool("get_stock", json!({"product": "nước suối 500ml"}))
            .text("Kho TP.HCM còn 460 thùng nước suối 500ml có thể bán.");
        let mut server = Server::new();
        let mut client = Client::connect(&mut server).unwrap();
        let tools = client.tools().unwrap();
        let qs = questions();
        let answer = ask(&llm, &mut client, &tools, qs[0].text).unwrap();
        assert_eq!(answer.steps.len(), 1);
        assert!(answer.sent_back.is_none());
        assert!(grade(&qs[0], &answer.reply, &answer.steps).right);
        // An invented number is caught even when the expected one is there.
        let g = grade(&qs[0], "Còn 460 thùng, khoảng 11.040 chai.", &answer.steps);
        assert!(!g.right && g.ungrounded == vec![11_040.0]);
        // Amounts written in words.
        assert_eq!(
            amounts_in("giá 112 nghìn, tổng 13,44 triệu, 2 kho"),
            vec![112_000.0, 13_440_000.0, 2.0]
        );
        assert!(mentions_date("Hẹn giao ngày 27/12.", "2026-12-27"));
        assert!(mentions_date("giao 2026-12-27", "2026-12-27"));
        assert!(!mentions_date("giao 28/12", "2026-12-27"));
    }

    #[test]
    fn a_reply_with_invented_numbers_is_sent_back_then_withheld() {
        let qs = questions();
        let mut server = Server::new();
        let mut client = Client::connect(&mut server).unwrap();
        let tools = client.tools().unwrap();
        // Sent back once, then answered from the tool.
        let llm = Scripted::new()
            .text("Giá 120.000 đ một thùng.")
            .tool(
                "get_price",
                json!({"product": "mì gói tôm chua cay", "quantity": 120}),
            )
            .text("Giá 112.000 đ một thùng, tổng 13.440.000 đ.");
        let answer = ask(&llm, &mut client, &tools, qs[2].text).unwrap();
        assert_eq!(
            answer.sent_back.as_deref(),
            Some("Giá 120.000 đ một thùng.")
        );
        assert!(!answer.withheld);
        assert!(grade(&qs[2], &answer.reply, &answer.steps).right);
        assert!(llm.requests()[1].user_text().contains("120.000"));
        // Invented twice: nothing is shown.
        let llm = Scripted::new()
            .text("Giá 120.000 đ.")
            .text("Giá 119.500 đ.");
        let answer = ask(&llm, &mut client, &tools, qs[2].text).unwrap();
        assert!(answer.withheld);
        assert_eq!(answer.reply, WITHHELD);
    }
}
