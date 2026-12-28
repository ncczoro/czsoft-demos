//! Invented changes: some with one planted mistake, some without.

use super::Sample;

const fn s(name: &'static str, lines: &'static [usize], diff: &'static str) -> Sample {
    Sample { name, diff, lines }
}

pub const SAMPLES: [Sample; 14] = [
    s(
        "loop runs one too far",
        &[14, 15],
        "+++ b/src/report.rs
@@ -12,3 +12,6 @@ fn sum_lines(items: &[Item]) -> i64 {
 fn total(items: &[Item]) -> i64 {
     let mut sum = 0;
+    for i in 0..=items.len() {
+        sum += items[i].cents;
+    }
     sum
 }
",
    ),
    s(
        "permission check without await",
        &[22],
        "+++ b/routes/admin.js
@@ -20,4 +20,7 @@ async function isAdmin(user) { return (await roles(user.id)).includes('admin'); }
 router.delete('/users/:id', async (req, res) => {
   const user = await currentUser(req);
+  if (!isAdmin(user)) {
+    return res.status(403).end();
+  }
   await users.remove(req.params.id);
   res.status(204).end();
",
    ),
    s(
        "query put together from input",
        &[31, 32],
        "+++ b/shop/search.py
@@ -29,3 +29,5 @@ def find_products(db, word):
     cursor = db.cursor()
     # name contains the word
+    query = \"SELECT id, name FROM products WHERE name LIKE '%\" + word + \"%'\"
+    cursor.execute(query)
     return cursor.fetchall()
",
    ),
    s(
        "average of nothing",
        &[8, 9],
        "+++ b/stats/rating.py
@@ -6,2 +6,5 @@ class Product:
     def rating(self):
         stars = [r.stars for r in self.reviews]
+        total = sum(stars)
+        return round(total / len(stars), 1)
 
",
    ),
    s(
        "ships what is not paid",
        &[41, 42],
        "+++ b/orders/ship.ts
@@ -39,3 +39,6 @@ export async function shipDue(orders: Order[]) {
   // send every paid order that has not left yet
   for (const order of orders) {
+    if (!order.paid && !order.shipped) {
+      await warehouse.send(order);
+    }
   }
 }
",
    ),
    s(
        "lock never released",
        &[19, 20, 21, 22],
        "+++ b/store/stock.go
@@ -17,4 +17,9 @@ type Stock struct { mu sync.Mutex; left map[string]int }
 func (s *Stock) Take(sku string, n int) error {
 	s.mu.Lock()
+	if s.left[sku] < n {
+		return ErrNotEnough
+	}
+	s.left[sku] -= n
+	s.mu.Unlock()
 	return nil
 }
",
    ),
    s(
        "month is one behind",
        &[5],
        "+++ b/invoice/number.js
@@ -3,3 +3,4 @@
 // invoice number: year, month, running number, such as 2026-03-0042
 function invoiceNumber(date, n) {
+  return `${date.getFullYear()}-${String(date.getMonth()).padStart(2, '0')}-${String(n).padStart(4, '0')}`;
 }
 
",
    ),
    s(
        "width used twice",
        &[12],
        "+++ b/geometry/parcel.kt
@@ -10,3 +10,4 @@ data class Parcel(val width: Double, val height: Double, val depth: Double) {
     /** volume in litres, sides in centimetres */
     fun litres(): Double {
+        return width * width * depth / 1000
     }
 }
",
    ),
    s(
        "fine: checks before dividing",
        &[],
        "+++ b/stats/rate.py
@@ -4,2 +4,5 @@ def conversion(orders, visits):
     \"\"\"Share of visits that end in an order.\"\"\"
+    if visits == 0:
+        return 0.0
+    return orders / visits
 
",
    ),
    s(
        "fine: query with parameters",
        &[],
        "+++ b/shop/customers.py
@@ -15,2 +15,4 @@ def by_email(db, email):
     cursor = db.cursor()
+    cursor.execute(\"SELECT id, name FROM customers WHERE email = %s\", (email,))
+    return cursor.fetchone()
 
",
    ),
    s(
        "fine: a name for a number",
        &[],
        "+++ b/src/session.rs
@@ -1,4 +1,5 @@
+const HALF_AN_HOUR: u64 = 30 * 60;
 
 pub fn expires(now: u64) -> u64 {
-    now + 1800
+    now + HALF_AN_HOUR
 }
",
    ),
    s(
        "fine: early return",
        &[],
        "+++ b/mail/send.ts
@@ -8,5 +8,6 @@ export async function remind(customer: Customer) {
-  if (customer.wantsMail) {
-    await mail.send(customer.email, 'reminder');
-  }
+  if (!customer.wantsMail) {
+    return;
+  }
+  await mail.send(customer.email, 'reminder');
 }
",
    ),
    s(
        "fine: a text in two languages",
        &[],
        "+++ b/i18n/buttons.json
@@ -2,3 +2,4 @@
   \"save\": { \"en\": \"Save\", \"de\": \"Speichern\" },
+  \"cancel\": { \"en\": \"Cancel\", \"de\": \"Abbrechen\" },
   \"send\": { \"en\": \"Send\", \"de\": \"Senden\" }
 }
",
    ),
    s(
        "fine: lock released on every way out",
        &[],
        "+++ b/store/reserve.go
@@ -30,3 +30,8 @@ func (s *Stock) Reserve(sku string) bool {
 	s.mu.Lock()
+	defer s.mu.Unlock()
+	if s.left[sku] == 0 {
+		return false
+	}
+	s.left[sku]--
 	return true
 }
",
    ),
];

/// Written after the questions were finished, never used to change them. The last mistake is of a kind
/// that none of the questions asks about.
pub const UNSEEN: [Sample; 14] = [
    s(
        "path from the address line",
        &[10, 11],
        "+++ b/files/download.js
@@ -8,3 +8,5 @@ const dir = '/srv/invoices/';
 app.get('/invoice', (req, res) => {
   // the customer downloads an invoice
+  const file = dir + req.query.file;
+  res.send(fs.readFileSync(file));
 });
",
    ),
    s(
        "first page left out",
        &[23, 24],
        "+++ b/api/orders.py
@@ -21,2 +21,5 @@ PER_PAGE = 50
 def orders_on_page(db, page):
     \"\"\"The first page is page 1.\"\"\"
+    start = page * PER_PAGE
+    return db.orders.order_by(\"id\").offset(start).limit(PER_PAGE)

",
    ),
    s(
        "seconds taken for milliseconds",
        &[7, 8],
        "+++ b/src/cache.ts
@@ -5,3 +5,5 @@ interface Entry { value: string; savedAt: number } // savedAt: Date.now()
 // entries are valid for ten minutes
 export function fresh(e: Entry): boolean {
+  const tenMinutes = 10 * 60;
+  return Date.now() - e.savedAt < tenMinutes;
 }
",
    ),
    s(
        "first of an empty list",
        &[33, 34],
        "+++ b/src/shipping.rs
@@ -31,3 +31,5 @@ struct Offer { carrier: String, cents: i64 }
 /// The cheapest offer. On some days no carrier answers.
 fn cheapest(mut offers: Vec<Offer>) -> Offer {
+    offers.sort_by_key(|o| o.cents);
+    offers.remove(0)
 }
",
    ),
    s(
        "file stays open",
        &[14, 15, 16, 17],
        "+++ b/src/Import.java
@@ -12,4 +12,8 @@ class Import {
     int lines(Path path) throws IOException {
         int n = 0;
+        BufferedReader in = Files.newBufferedReader(path);
+        while (in.readLine() != null) {
+            n++;
+        }
         return n;
     }
",
    ),
    s(
        "discount for the others",
        &[5, 6],
        "+++ b/pricing/discount.rb
@@ -3,4 +3,6 @@ class Pricing
   # customers with more than ten orders get 5 percent off
   def price(customer, cents)
+    return cents if customer.orders.count > 10
+    (cents * 0.95).round
   end
 end
",
    ),
    s(
        "sender and receiver mixed up",
        &[16, 17],
        "+++ b/Bank/Transfers.cs
@@ -14,3 +14,5 @@ record Transfer(Account From, Account To, decimal Amount);
     // takes the money from one account and puts it into the other
     void Book(Transfer t) {
+        t.From.Balance -= t.Amount;
+        t.From.Balance += t.Amount;
     }
",
    ),
    s(
        "charges three times",
        &[20, 21, 22, 23, 24],
        "+++ b/pay/charge.py
@@ -18,2 +18,8 @@ from pay import gateway, Timeout
 def charge(card, cents):
     \"\"\"Charges the card once, and tries again if the gateway does not answer.\"\"\"
+    for attempt in range(3):
+        try:
+            gateway.charge(card, cents)
+        except Timeout:
+            continue

",
    ),
    s(
        "fine: name is escaped",
        &[],
        "+++ b/web/greeting.py
@@ -9,1 +9,3 @@ from markupsafe import escape
 def greeting(name):
+    return \"<p>Hello \" + str(escape(name)) + \"</p>\"

",
    ),
    s(
        "fine: number of pages",
        &[],
        "+++ b/src/pages.ts
@@ -2,3 +2,4 @@
 // 101 orders with 50 on a page make 3 pages
 export function pages(orders: number, perPage: number): number {
+  return Math.max(1, Math.ceil(orders / perPage));
 }
",
    ),
    s(
        "fine: file closes itself",
        &[],
        "+++ b/tools/count.py
@@ -6,2 +6,5 @@ import sys
 def count_lines(path):
     \"\"\"Number of lines in a file.\"\"\"
+    with open(path, encoding=\"utf-8\") as f:
+        return sum(1 for _ in f)

",
    ),
    s(
        "fine: waits for both",
        &[],
        "+++ b/routes/summary.js
@@ -11,3 +11,5 @@
 router.get('/summary', async (req, res) => {
   const user = await currentUser(req);
+  const [orders, points] = await Promise.all([ordersOf(user.id), pointsOf(user.id)]);
+  res.json({ orders, points });
 });
",
    ),
    s(
        "fine: empty list is no problem",
        &[],
        "+++ b/src/newest.rs
@@ -17,3 +17,4 @@ struct Review { written: u64, text: String }
 /// The newest review, if there is one.
 fn newest(reviews: &[Review]) -> Option<&Review> {
+    reviews.iter().max_by_key(|r| r.written)
 }
",
    ),
    s(
        "fine: a longer text",
        &[],
        "+++ b/mail/texts.go
@@ -4,4 +4,4 @@ var texts = map[string]string{
 	\"paid\":    \"Thank you, we have received your payment.\",
-	\"shipped\": \"Your parcel is on its way.\",
+	\"shipped\": \"Your parcel is on its way and should arrive in three working days.\",
 	\"late\":    \"Your parcel is late. We are sorry.\",
 }
",
    ),
];
