"""Has Babel write dates and amounts in the style of 26 countries, each with its true value.

    pip install Babel
    python3 intl-formats/prepare.py > babel.tsv
    cargo run --release -p intl-formats -- --check babel.tsv
"""

import random
from datetime import date, timedelta

from babel.dates import format_date
from babel.numbers import format_currency

COUNTRIES = """US en_US USD, GB en_GB GBP, IE en_IE EUR, AU en_AU AUD, IN en_IN INR, DE de_DE EUR, AT de_AT EUR,
    CH de_CH CHF, FR fr_FR EUR, ES es_ES EUR, IT it_IT EUR, PT pt_PT EUR, BR pt_BR BRL, NL nl_NL EUR, PL pl_PL PLN,
    CZ cs_CZ CZK, SE sv_SE SEK, NO nb_NO NOK, DK da_DK DKK, FI fi_FI EUR, HU hu_HU HUF, TR tr_TR TRY, JP ja_JP JPY,
    KR ko_KR KRW, CN zh_CN CNY, VN vi_VN VND"""
WITHOUT_CENTS = {"JPY", "KRW", "VND", "HUF"}

random.seed(20261228)
for country, locale, currency in (entry.split() for entry in COUNTRIES.split(",")):
    for style in ("short", "medium", "long", "full"):
        for _ in range(100):
            day = date(2000, 1, 1) + timedelta(random.randrange(12000))
            print(country, "date", format_date(day, style, locale=locale).replace("\t", " "), day.isoformat(), sep="\t")
    for _ in range(400):
        value = round(10 ** random.uniform(0, 7), 0 if currency in WITHOUT_CENTS else 2)
        value = int(value) if currency in WITHOUT_CENTS else value
        print(country, "money", format_currency(value, currency, locale=locale), f"{value} {currency}", sep="\t")
