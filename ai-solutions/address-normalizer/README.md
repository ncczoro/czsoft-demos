# Old addresses, new provinces (AI solution 49)

On 1 July 2025 Vietnam's 63 provinces became 34, and districts stopped existing. Customer lists, delivery
addresses and invoices written before then still say "Quận Hải Châu" or "Tỉnh Bình Dương", often typed in a hurry:
"tp vung tau", "TP.HCM", "Bình Đinh", "88 Nguyễn Văn Linh Q7 HCM". This demo finds the old province however it is
written, gives its name on a given date and rewrites the address. The mapping is law, not a guess, so this is
code: **no model**.

## How it works

1. **Finding the old province.** The parts of the address are read from the end, and the surest evidence wins:
   1. a part that is a province's name, with or without accents and "Tỉnh" or "TP.", or one of 22 other ways of
      writing one ("TP.HCM", "Sài Gòn", "BRVT", "Hà Tây");
   2. a city or district that belongs to one province ("Thủ Dầu Một" is in Bình Dương; 88 places);
   3. a part one letter away from exactly one province name ("Bình Đinh"), unless it is marked as a district or
      ward;
   4. in an address written without commas, its last words ("… Q7 HCM"). Province names only: streets are often
      named after districts.
2. **The province on a date.** The table in Resolution 202/2025/QH15 (63 provinces into 34) applies from 1 July
   2025, when the merged provinces began operating. Cities count from their own dates: six from 1 July 2025,
   Đồng Nai from 30 April 2026, Quảng Ninh from 1 September 2026 and Bắc Ninh from 20 September 2026.
3. **Rewriting.** The province is written in full ("Thành phố Hồ Chí Minh", "Tỉnh Đắk Lắk"), the district part is
   removed, and each change gets a note:

```text
15 Lê Lợi, P.3, TP Thủ Dầu Một, Bình Dương
  → 15 Lê Lợi, P.3, Thành phố Hồ Chí Minh
    · removed "TP Thủ Dầu Một": districts no longer exist
    · Bình Dương is now part of Thành phố Hồ Chí Minh
    · the ward or commune may have merged too: check it against the province's list
```

## What the code guarantees (tests in `src/lib.rs`)

- The 63 provinces map to 34. Each new province keeps an old name, and the 11 left alone are the 11 the
  resolution names.
- The answer depends on the date: Bình Dương is a province on 30 June 2025 and part of Hồ Chí Minh City the next
  day; Bình Phước is part of the province of Đồng Nai on 1 January 2026 and of the city of Đồng Nai on 1 May 2026.
- Abbreviations, missing accents, a one-letter typo and a district without a province are read. "Ấp 3, huyện
  Châu Thành" gives no province: there is a Châu Thành in several provinces.
- An exact district beats a province one letter away: "Gia Lâm" is in Hà Nội, not Gia Lai.
- Without commas, "88 Nguyễn Văn Linh Q7 HCM" is read, and "56 Xa lộ Hà Nội" (a road in Hồ Chí Minh City) is not
  read as Hà Nội.
- An address dated before 1 July 2025 is left as it is.

## Run it

```sh
cargo run --release -p address-normalizer    # no model needed
cargo test -p address-normalizer
```

## Measured

On 24 December 2026:

| Province written as                             | Addresses | Found right | Found wrong | Exact-name rule right |
| ----------------------------------------------- | --------: | ----------: | ----------: | --------------------: |
| full ("Tỉnh Bình Định")                         |       189 |         189 |           0 |                   189 |
| name only ("Bình Định")                         |       189 |         189 |           0 |                   189 |
| no accents, lower case ("binh dinh")            |       189 |         189 |           0 |                     0 |
| abbreviated ("TP.HCM", "BRVT", "T. Bình Định")  |       189 |         189 |           0 |                     0 |
| one letter wrong ("Bình Đinh")                  |       189 |         189 |           0 |                     0 |
| no province, a known city or district           |        84 |          84 |           0 |                     0 |

- **Generated addresses**: 1,029 over three seeds, every province in every style. All found. The exact-name rule
  (the last part against the 63 names, as written) finds the 378 written in full or by name and none of the rest.
  471 of the 1,029 (45.8%) are in a province with a different name today. The district-only addresses use one
  place for each of the 28 provinces that have a place in the table, so they test 28 of the 88 places.
- **Hand-written addresses**: 13 of 14 right, 1 not found, none in a wrong province. "Lô B2 KCN Tân Bình" is not
  found: districts at the end of an address without commas are not read.
- **15 more, written after the first run**: 12 right, 2 not found, 1 wrong. "Hai Bà Trưng, Q1" is read as the
  district of Hà Nội, but with "Q1" it is the street in Hồ Chí Minh City. "Quận 10" is not read as Hồ Chí Minh City,
  though numbered districts existed only there.
- **Speed**: the 1,029 addresses in about 62 ms with the comparison rule, about 0.06 ms each.
- **Changed after the first run**: the first version tried spelling before places, so "Hải Châu", a district of
  Đà Nẵng, was read as Lai Châu, one letter away. That was 3 of the 84 district-only addresses (one per seed) and
  one hand-written address. It also did not read addresses without commas: 2 more of the hand-written ones. Both
  are fixed. The 15 later addresses were written before the fixes and scored 10 right, 4 not found and 1 wrong
  before them. The same person wrote the rules and every test address, so the generated results show the rules
  are consistent, not how they do on your customer list.

## Limits

- **Wards and communes are not mapped.** They were merged too. Rewriting them needs each province's list, which
  this demo does not have, so every rewritten address carries a note to check it.
- The place table is small: 88 of the hundreds of old districts and towns. A district missing from it gives
  "not found".
- Streets named after districts can mislead (the "Hai Bà Trưng" case above). "Not found" is the safe outcome: ask
  the customer.
- Without commas, the district stays in the rewritten address ("88 Nguyễn Văn Linh Q7, Thành phố Hồ Chí Minh").
- The 2026 city dates come from Wikipedia, which cites the resolutions. Check the resolution texts before relying
  on them.

## Sources

- Resolution 202/2025/QH15 on rearranging provincial units:
  [signed text on chinhphu.vn](https://datafiles.chinhphu.vn/cpp/files/vbpq/2025/6/202qh.signed.pdf). It took
  effect on 12 June 2025; the merged provinces began operating on 1 July 2025
  ([Báo Chính phủ](https://baochinhphu.vn/nghi-quyet-cua-quoc-hoi-ve-sap-xep-don-vi-hanh-chinh-cap-tinh-102250612191145158.htm)).
- [Đơn vị hành chính cấp tỉnh (Việt Nam)](https://vi.wikipedia.org/wiki/%C4%90%C6%A1n_v%E1%BB%8B_h%C3%A0nh_ch%C3%ADnh_c%E1%BA%A5p_t%E1%BB%89nh_(Vi%E1%BB%87t_Nam)),
  Vietnamese Wikipedia, for the table and the 2026 cities (Resolutions 36/2026/QH16 and 39/2026/QH16).
- [2025 Vietnamese administrative reforms](https://en.wikipedia.org/wiki/2025_Vietnamese_administrative_reforms),
  English Wikipedia, on the end of districts.

Synthetic data only: the addresses are invented.
