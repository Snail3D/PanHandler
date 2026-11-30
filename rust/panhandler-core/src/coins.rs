// GENERATED from src/utils/coinReferences.ts by scripts/gen_coins.py -- do not edit by hand.
// `cargo test` checks the count against the TypeScript table.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Coin {
    pub name: &'static str,
    pub native_name: Option<&'static str>,
    /// Diameter in millimetres.
    pub diameter_mm: f64,
    pub currency: &'static str,
    pub country: &'static str,
    pub value: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CoinCategory {
    pub label: &'static str,
    pub native_label: Option<&'static str>,
    pub coins: &'static [Coin],
}

pub static COIN_CATEGORIES: &[CoinCategory] = &[
    CoinCategory {
        label: "United States (USD)",
        native_label: None,
        coins: &[
            Coin { name: "Penny", native_name: None, diameter_mm: 19.05, currency: "USD", country: "USA", value: "1¢" },
            Coin { name: "Nickel", native_name: None, diameter_mm: 21.21, currency: "USD", country: "USA", value: "5¢" },
            Coin { name: "Dime", native_name: None, diameter_mm: 17.91, currency: "USD", country: "USA", value: "10¢" },
            Coin { name: "Quarter", native_name: None, diameter_mm: 24.26, currency: "USD", country: "USA", value: "25¢" },
            Coin { name: "Half Dollar", native_name: None, diameter_mm: 30.61, currency: "USD", country: "USA", value: "50¢" },
            Coin { name: "Dollar Coin", native_name: None, diameter_mm: 26.49, currency: "USD", country: "USA", value: "$1" },
        ],
    },
    CoinCategory {
        label: "Canada (CAD)",
        native_label: Some("Canada (CAD)"),
        coins: &[
            Coin { name: "Penny", native_name: Some("Cent"), diameter_mm: 19.05, currency: "CAD", country: "Canada", value: "1¢" },
            Coin { name: "Nickel", native_name: Some("Cinq cents"), diameter_mm: 21.2, currency: "CAD", country: "Canada", value: "5¢" },
            Coin { name: "Dime", native_name: Some("Dix cents"), diameter_mm: 18.03, currency: "CAD", country: "Canada", value: "10¢" },
            Coin { name: "Quarter", native_name: Some("Vingt-cinq cents"), diameter_mm: 23.88, currency: "CAD", country: "Canada", value: "25¢" },
            Coin { name: "Loonie", native_name: Some("Dollar"), diameter_mm: 26.5, currency: "CAD", country: "Canada", value: "$1" },
            Coin { name: "Toonie", native_name: Some("Deux dollars"), diameter_mm: 28.0, currency: "CAD", country: "Canada", value: "$2" },
        ],
    },
    CoinCategory {
        label: "Mexico (MXN)",
        native_label: Some("México (MXN)"),
        coins: &[
            Coin { name: "10 Centavos", native_name: None, diameter_mm: 14.0, currency: "MXN", country: "Mexico", value: "$0.10" },
            Coin { name: "20 Centavos", native_name: None, diameter_mm: 15.5, currency: "MXN", country: "Mexico", value: "$0.20" },
            Coin { name: "50 Centavos", native_name: None, diameter_mm: 17.0, currency: "MXN", country: "Mexico", value: "$0.50" },
            Coin { name: "1 Peso", native_name: None, diameter_mm: 21.0, currency: "MXN", country: "Mexico", value: "$1" },
            Coin { name: "2 Pesos", native_name: None, diameter_mm: 23.0, currency: "MXN", country: "Mexico", value: "$2" },
            Coin { name: "5 Pesos", native_name: None, diameter_mm: 25.5, currency: "MXN", country: "Mexico", value: "$5" },
            Coin { name: "10 Pesos", native_name: None, diameter_mm: 28.0, currency: "MXN", country: "Mexico", value: "$10" },
            Coin { name: "20 Pesos", native_name: None, diameter_mm: 32.0, currency: "MXN", country: "Mexico", value: "$20" },
        ],
    },
    CoinCategory {
        label: "Eurozone (EUR)",
        native_label: None,
        coins: &[
            Coin { name: "1 Cent", native_name: None, diameter_mm: 16.25, currency: "EUR", country: "Europe", value: "€0.01" },
            Coin { name: "2 Cents", native_name: None, diameter_mm: 18.75, currency: "EUR", country: "Europe", value: "€0.02" },
            Coin { name: "5 Cents", native_name: None, diameter_mm: 21.25, currency: "EUR", country: "Europe", value: "€0.05" },
            Coin { name: "10 Cents", native_name: None, diameter_mm: 19.75, currency: "EUR", country: "Europe", value: "€0.10" },
            Coin { name: "20 Cents", native_name: None, diameter_mm: 22.25, currency: "EUR", country: "Europe", value: "€0.20" },
            Coin { name: "50 Cents", native_name: None, diameter_mm: 24.25, currency: "EUR", country: "Europe", value: "€0.50" },
            Coin { name: "1 Euro", native_name: None, diameter_mm: 23.25, currency: "EUR", country: "Europe", value: "€1" },
            Coin { name: "2 Euro", native_name: None, diameter_mm: 25.75, currency: "EUR", country: "Europe", value: "€2" },
        ],
    },
    CoinCategory {
        label: "United Kingdom (GBP)",
        native_label: None,
        coins: &[
            Coin { name: "1 Penny", native_name: None, diameter_mm: 20.3, currency: "GBP", country: "UK", value: "1p" },
            Coin { name: "2 Pence", native_name: None, diameter_mm: 25.9, currency: "GBP", country: "UK", value: "2p" },
            Coin { name: "5 Pence", native_name: None, diameter_mm: 18.0, currency: "GBP", country: "UK", value: "5p" },
            Coin { name: "10 Pence", native_name: None, diameter_mm: 24.5, currency: "GBP", country: "UK", value: "10p" },
            Coin { name: "20 Pence", native_name: None, diameter_mm: 21.4, currency: "GBP", country: "UK", value: "20p" },
            Coin { name: "50 Pence", native_name: None, diameter_mm: 27.3, currency: "GBP", country: "UK", value: "50p" },
            Coin { name: "1 Pound", native_name: None, diameter_mm: 23.43, currency: "GBP", country: "UK", value: "£1" },
            Coin { name: "2 Pounds", native_name: None, diameter_mm: 28.4, currency: "GBP", country: "UK", value: "£2" },
        ],
    },
    CoinCategory {
        label: "Japan (JPY)",
        native_label: Some("日本 (JPY)"),
        coins: &[
            Coin { name: "1 Yen", native_name: Some("一円"), diameter_mm: 20.0, currency: "JPY", country: "Japan", value: "¥1" },
            Coin { name: "5 Yen", native_name: Some("五円"), diameter_mm: 22.0, currency: "JPY", country: "Japan", value: "¥5" },
            Coin { name: "10 Yen", native_name: Some("十円"), diameter_mm: 23.5, currency: "JPY", country: "Japan", value: "¥10" },
            Coin { name: "50 Yen", native_name: Some("五十円"), diameter_mm: 21.0, currency: "JPY", country: "Japan", value: "¥50" },
            Coin { name: "100 Yen", native_name: Some("百円"), diameter_mm: 22.6, currency: "JPY", country: "Japan", value: "¥100" },
            Coin { name: "500 Yen", native_name: Some("五百円"), diameter_mm: 26.5, currency: "JPY", country: "Japan", value: "¥500" },
        ],
    },
    CoinCategory {
        label: "China (CNY)",
        native_label: Some("中国 (CNY)"),
        coins: &[
            Coin { name: "1 Fen", native_name: Some("一分"), diameter_mm: 18.0, currency: "CNY", country: "China", value: "¥0.01" },
            Coin { name: "5 Fen", native_name: Some("五分"), diameter_mm: 20.0, currency: "CNY", country: "China", value: "¥0.05" },
            Coin { name: "1 Jiao", native_name: Some("一角"), diameter_mm: 19.0, currency: "CNY", country: "China", value: "¥0.10" },
            Coin { name: "5 Jiao", native_name: Some("五角"), diameter_mm: 20.5, currency: "CNY", country: "China", value: "¥0.50" },
            Coin { name: "1 Yuan", native_name: Some("一元"), diameter_mm: 25.0, currency: "CNY", country: "China", value: "¥1" },
        ],
    },
    CoinCategory {
        label: "Australia (AUD)",
        native_label: None,
        coins: &[
            Coin { name: "5 Cents", native_name: None, diameter_mm: 19.41, currency: "AUD", country: "Australia", value: "$0.05" },
            Coin { name: "10 Cents", native_name: None, diameter_mm: 23.60, currency: "AUD", country: "Australia", value: "$0.10" },
            Coin { name: "20 Cents", native_name: None, diameter_mm: 28.52, currency: "AUD", country: "Australia", value: "$0.20" },
            Coin { name: "50 Cents", native_name: None, diameter_mm: 31.51, currency: "AUD", country: "Australia", value: "$0.50" },
            Coin { name: "1 Dollar", native_name: None, diameter_mm: 25.00, currency: "AUD", country: "Australia", value: "$1" },
            Coin { name: "2 Dollars", native_name: None, diameter_mm: 20.50, currency: "AUD", country: "Australia", value: "$2" },
        ],
    },
    CoinCategory {
        label: "India (INR)",
        native_label: Some("भारत (INR)"),
        coins: &[
            Coin { name: "50 Paise", native_name: Some("पचास पैसे"), diameter_mm: 19.0, currency: "INR", country: "India", value: "₹0.50" },
            Coin { name: "1 Rupee", native_name: Some("एक रुपया"), diameter_mm: 25.0, currency: "INR", country: "India", value: "₹1" },
            Coin { name: "2 Rupees", native_name: Some("दो रुपये"), diameter_mm: 27.0, currency: "INR", country: "India", value: "₹2" },
            Coin { name: "5 Rupees", native_name: Some("पाँच रुपये"), diameter_mm: 23.0, currency: "INR", country: "India", value: "₹5" },
            Coin { name: "10 Rupees", native_name: Some("दस रुपये"), diameter_mm: 27.0, currency: "INR", country: "India", value: "₹10" },
        ],
    },
    CoinCategory {
        label: "Brazil (BRL)",
        native_label: Some("Brasil (BRL)"),
        coins: &[
            Coin { name: "5 Centavos", native_name: None, diameter_mm: 22.0, currency: "BRL", country: "Brazil", value: "R$0.05" },
            Coin { name: "10 Centavos", native_name: None, diameter_mm: 20.0, currency: "BRL", country: "Brazil", value: "R$0.10" },
            Coin { name: "25 Centavos", native_name: None, diameter_mm: 25.0, currency: "BRL", country: "Brazil", value: "R$0.25" },
            Coin { name: "50 Centavos", native_name: None, diameter_mm: 23.0, currency: "BRL", country: "Brazil", value: "R$0.50" },
            Coin { name: "1 Real", native_name: None, diameter_mm: 27.0, currency: "BRL", country: "Brazil", value: "R$1" },
        ],
    },
    CoinCategory {
        label: "South Korea (KRW)",
        native_label: Some("대한민국 (KRW)"),
        coins: &[
            Coin { name: "10 Won", native_name: Some("십원"), diameter_mm: 22.86, currency: "KRW", country: "South Korea", value: "₩10" },
            Coin { name: "50 Won", native_name: Some("오십원"), diameter_mm: 21.6, currency: "KRW", country: "South Korea", value: "₩50" },
            Coin { name: "100 Won", native_name: Some("백원"), diameter_mm: 24.0, currency: "KRW", country: "South Korea", value: "₩100" },
            Coin { name: "500 Won", native_name: Some("오백원"), diameter_mm: 26.5, currency: "KRW", country: "South Korea", value: "₩500" },
        ],
    },
    CoinCategory {
        label: "Switzerland (CHF)",
        native_label: Some("Schweiz (CHF)"),
        coins: &[
            Coin { name: "5 Rappen", native_name: Some("5 Centimes"), diameter_mm: 17.15, currency: "CHF", country: "Switzerland", value: "CHF 0.05" },
            Coin { name: "10 Rappen", native_name: Some("10 Centimes"), diameter_mm: 19.15, currency: "CHF", country: "Switzerland", value: "CHF 0.10" },
            Coin { name: "20 Rappen", native_name: Some("20 Centimes"), diameter_mm: 21.05, currency: "CHF", country: "Switzerland", value: "CHF 0.20" },
            Coin { name: "1/2 Franc", native_name: Some("1/2 Franken"), diameter_mm: 18.20, currency: "CHF", country: "Switzerland", value: "CHF 0.50" },
            Coin { name: "1 Franc", native_name: Some("1 Franken"), diameter_mm: 23.20, currency: "CHF", country: "Switzerland", value: "CHF 1" },
            Coin { name: "2 Francs", native_name: Some("2 Franken"), diameter_mm: 27.40, currency: "CHF", country: "Switzerland", value: "CHF 2" },
            Coin { name: "5 Francs", native_name: Some("5 Franken"), diameter_mm: 31.45, currency: "CHF", country: "Switzerland", value: "CHF 5" },
        ],
    },
    CoinCategory {
        label: "Russia (RUB)",
        native_label: Some("Россия (RUB)"),
        coins: &[
            Coin { name: "1 Kopek", native_name: Some("1 копейка"), diameter_mm: 15.5, currency: "RUB", country: "Russia", value: "1₽" },
            Coin { name: "5 Kopeks", native_name: Some("5 копеек"), diameter_mm: 18.5, currency: "RUB", country: "Russia", value: "5₽" },
            Coin { name: "10 Kopeks", native_name: Some("10 копеек"), diameter_mm: 17.5, currency: "RUB", country: "Russia", value: "10₽" },
            Coin { name: "50 Kopeks", native_name: Some("50 копеек"), diameter_mm: 19.5, currency: "RUB", country: "Russia", value: "50₽" },
            Coin { name: "1 Ruble", native_name: Some("1 рубль"), diameter_mm: 20.5, currency: "RUB", country: "Russia", value: "1₽" },
            Coin { name: "2 Rubles", native_name: Some("2 рубля"), diameter_mm: 23.0, currency: "RUB", country: "Russia", value: "2₽" },
            Coin { name: "5 Rubles", native_name: Some("5 рублей"), diameter_mm: 25.0, currency: "RUB", country: "Russia", value: "5₽" },
            Coin { name: "10 Rubles", native_name: Some("10 рублей"), diameter_mm: 22.0, currency: "RUB", country: "Russia", value: "10₽" },
        ],
    },
    CoinCategory {
        label: "South Africa (ZAR)",
        native_label: None,
        coins: &[
            Coin { name: "10 Cents", native_name: None, diameter_mm: 16.0, currency: "ZAR", country: "South Africa", value: "R0.10" },
            Coin { name: "20 Cents", native_name: None, diameter_mm: 19.0, currency: "ZAR", country: "South Africa", value: "R0.20" },
            Coin { name: "50 Cents", native_name: None, diameter_mm: 22.0, currency: "ZAR", country: "South Africa", value: "R0.50" },
            Coin { name: "1 Rand", native_name: None, diameter_mm: 20.0, currency: "ZAR", country: "South Africa", value: "R1" },
            Coin { name: "2 Rand", native_name: None, diameter_mm: 23.0, currency: "ZAR", country: "South Africa", value: "R2" },
            Coin { name: "5 Rand", native_name: None, diameter_mm: 26.0, currency: "ZAR", country: "South Africa", value: "R5" },
        ],
    },
    CoinCategory {
        label: "New Zealand (NZD)",
        native_label: None,
        coins: &[
            Coin { name: "10 Cents", native_name: None, diameter_mm: 20.5, currency: "NZD", country: "New Zealand", value: "$0.10" },
            Coin { name: "20 Cents", native_name: None, diameter_mm: 21.75, currency: "NZD", country: "New Zealand", value: "$0.20" },
            Coin { name: "50 Cents", native_name: None, diameter_mm: 24.75, currency: "NZD", country: "New Zealand", value: "$0.50" },
            Coin { name: "1 Dollar", native_name: None, diameter_mm: 23.0, currency: "NZD", country: "New Zealand", value: "$1" },
            Coin { name: "2 Dollars", native_name: None, diameter_mm: 26.5, currency: "NZD", country: "New Zealand", value: "$2" },
        ],
    },
    CoinCategory {
        label: "Singapore (SGD)",
        native_label: None,
        coins: &[
            Coin { name: "5 Cents", native_name: None, diameter_mm: 16.75, currency: "SGD", country: "Singapore", value: "$0.05" },
            Coin { name: "10 Cents", native_name: None, diameter_mm: 18.50, currency: "SGD", country: "Singapore", value: "$0.10" },
            Coin { name: "20 Cents", native_name: None, diameter_mm: 21.36, currency: "SGD", country: "Singapore", value: "$0.20" },
            Coin { name: "50 Cents", native_name: None, diameter_mm: 24.66, currency: "SGD", country: "Singapore", value: "$0.50" },
            Coin { name: "1 Dollar", native_name: None, diameter_mm: 24.26, currency: "SGD", country: "Singapore", value: "$1" },
        ],
    },
    CoinCategory {
        label: "Turkey (TRY)",
        native_label: Some("Türkiye (TRY)"),
        coins: &[
            Coin { name: "5 Kuruş", native_name: None, diameter_mm: 16.5, currency: "TRY", country: "Turkey", value: "₺0.05" },
            Coin { name: "10 Kuruş", native_name: None, diameter_mm: 18.5, currency: "TRY", country: "Turkey", value: "₺0.10" },
            Coin { name: "25 Kuruş", native_name: None, diameter_mm: 20.5, currency: "TRY", country: "Turkey", value: "₺0.25" },
            Coin { name: "50 Kuruş", native_name: None, diameter_mm: 23.0, currency: "TRY", country: "Turkey", value: "₺0.50" },
            Coin { name: "1 Lira", native_name: None, diameter_mm: 26.0, currency: "TRY", country: "Turkey", value: "₺1" },
        ],
    },
    CoinCategory {
        label: "Poland (PLN)",
        native_label: Some("Polska (PLN)"),
        coins: &[
            Coin { name: "1 Grosz", native_name: None, diameter_mm: 15.5, currency: "PLN", country: "Poland", value: "1gr" },
            Coin { name: "2 Grosze", native_name: None, diameter_mm: 17.5, currency: "PLN", country: "Poland", value: "2gr" },
            Coin { name: "5 Groszy", native_name: None, diameter_mm: 19.5, currency: "PLN", country: "Poland", value: "5gr" },
            Coin { name: "10 Groszy", native_name: None, diameter_mm: 16.5, currency: "PLN", country: "Poland", value: "10gr" },
            Coin { name: "20 Groszy", native_name: None, diameter_mm: 18.5, currency: "PLN", country: "Poland", value: "20gr" },
            Coin { name: "50 Groszy", native_name: None, diameter_mm: 20.5, currency: "PLN", country: "Poland", value: "50gr" },
            Coin { name: "1 Złoty", native_name: None, diameter_mm: 23.0, currency: "PLN", country: "Poland", value: "1zł" },
            Coin { name: "2 Złote", native_name: None, diameter_mm: 21.5, currency: "PLN", country: "Poland", value: "2zł" },
            Coin { name: "5 Złotych", native_name: None, diameter_mm: 24.0, currency: "PLN", country: "Poland", value: "5zł" },
        ],
    },
    CoinCategory {
        label: "Nigeria (NGN)",
        native_label: None,
        coins: &[
            Coin { name: "50 Kobo", native_name: None, diameter_mm: 21.8, currency: "NGN", country: "Nigeria", value: "₦0.50" },
            Coin { name: "1 Naira", native_name: None, diameter_mm: 25.0, currency: "NGN", country: "Nigeria", value: "₦1" },
            Coin { name: "2 Naira", native_name: None, diameter_mm: 27.0, currency: "NGN", country: "Nigeria", value: "₦2" },
        ],
    },
    CoinCategory {
        label: "Kenya (KES)",
        native_label: None,
        coins: &[
            Coin { name: "50 Cents", native_name: None, diameter_mm: 18.5, currency: "KES", country: "Kenya", value: "50¢" },
            Coin { name: "1 Shilling", native_name: None, diameter_mm: 21.0, currency: "KES", country: "Kenya", value: "KSh 1" },
            Coin { name: "5 Shillings", native_name: None, diameter_mm: 23.5, currency: "KES", country: "Kenya", value: "KSh 5" },
            Coin { name: "10 Shillings", native_name: None, diameter_mm: 26.0, currency: "KES", country: "Kenya", value: "KSh 10" },
            Coin { name: "20 Shillings", native_name: None, diameter_mm: 28.5, currency: "KES", country: "Kenya", value: "KSh 20" },
        ],
    },
    CoinCategory {
        label: "Egypt (EGP)",
        native_label: Some("مصر (EGP)"),
        coins: &[
            Coin { name: "25 Piastres", native_name: Some("٢٥ قرش"), diameter_mm: 20.0, currency: "EGP", country: "Egypt", value: "25pt" },
            Coin { name: "50 Piastres", native_name: Some("٥٠ قرش"), diameter_mm: 22.0, currency: "EGP", country: "Egypt", value: "50pt" },
            Coin { name: "1 Pound", native_name: Some("١ جنيه"), diameter_mm: 25.0, currency: "EGP", country: "Egypt", value: "£E1" },
        ],
    },
    CoinCategory {
        label: "Philippines (PHP)",
        native_label: Some("Pilipinas (PHP)"),
        coins: &[
            Coin { name: "1 Piso", native_name: None, diameter_mm: 24.0, currency: "PHP", country: "Philippines", value: "₱1" },
            Coin { name: "5 Piso", native_name: None, diameter_mm: 27.0, currency: "PHP", country: "Philippines", value: "₱5" },
            Coin { name: "10 Piso", native_name: None, diameter_mm: 26.5, currency: "PHP", country: "Philippines", value: "₱10" },
            Coin { name: "20 Piso", native_name: None, diameter_mm: 23.5, currency: "PHP", country: "Philippines", value: "₱20" },
        ],
    },
    CoinCategory {
        label: "Indonesia (IDR)",
        native_label: None,
        coins: &[
            Coin { name: "100 Rupiah", native_name: None, diameter_mm: 18.0, currency: "IDR", country: "Indonesia", value: "Rp100" },
            Coin { name: "200 Rupiah", native_name: None, diameter_mm: 20.0, currency: "IDR", country: "Indonesia", value: "Rp200" },
            Coin { name: "500 Rupiah", native_name: None, diameter_mm: 24.0, currency: "IDR", country: "Indonesia", value: "Rp500" },
            Coin { name: "1000 Rupiah", native_name: None, diameter_mm: 26.0, currency: "IDR", country: "Indonesia", value: "Rp1,000" },
        ],
    },
    CoinCategory {
        label: "Thailand (THB)",
        native_label: Some("ไทย (THB)"),
        coins: &[
            Coin { name: "25 Satang", native_name: Some("๒๕ สตางค์"), diameter_mm: 16.0, currency: "THB", country: "Thailand", value: "฿0.25" },
            Coin { name: "50 Satang", native_name: Some("๕๐ สตางค์"), diameter_mm: 18.0, currency: "THB", country: "Thailand", value: "฿0.50" },
            Coin { name: "1 Baht", native_name: Some("๑ บาท"), diameter_mm: 20.0, currency: "THB", country: "Thailand", value: "฿1" },
            Coin { name: "2 Baht", native_name: Some("๒ บาท"), diameter_mm: 21.75, currency: "THB", country: "Thailand", value: "฿2" },
            Coin { name: "5 Baht", native_name: Some("๕ บาท"), diameter_mm: 24.0, currency: "THB", country: "Thailand", value: "฿5" },
            Coin { name: "10 Baht", native_name: Some("๑๐ บาท"), diameter_mm: 26.0, currency: "THB", country: "Thailand", value: "฿10" },
        ],
    },
    CoinCategory {
        label: "Vietnam (VND)",
        native_label: Some("Việt Nam (VND)"),
        coins: &[
            Coin { name: "200 Đồng", native_name: None, diameter_mm: 17.0, currency: "VND", country: "Vietnam", value: "₫200" },
            Coin { name: "500 Đồng", native_name: None, diameter_mm: 19.0, currency: "VND", country: "Vietnam", value: "₫500" },
            Coin { name: "1000 Đồng", native_name: None, diameter_mm: 20.0, currency: "VND", country: "Vietnam", value: "₫1,000" },
            Coin { name: "2000 Đồng", native_name: None, diameter_mm: 21.5, currency: "VND", country: "Vietnam", value: "₫2,000" },
            Coin { name: "5000 Đồng", native_name: None, diameter_mm: 24.5, currency: "VND", country: "Vietnam", value: "₫5,000" },
        ],
    },
    CoinCategory {
        label: "Bangladesh (BDT)",
        native_label: Some("বাংলাদেশ (BDT)"),
        coins: &[
            Coin { name: "1 Taka", native_name: Some("১ টাকা"), diameter_mm: 20.0, currency: "BDT", country: "Bangladesh", value: "৳1" },
            Coin { name: "2 Taka", native_name: Some("২ টাকা"), diameter_mm: 23.0, currency: "BDT", country: "Bangladesh", value: "৳2" },
            Coin { name: "5 Taka", native_name: Some("৫ টাকা"), diameter_mm: 26.0, currency: "BDT", country: "Bangladesh", value: "৳5" },
        ],
    },
    CoinCategory {
        label: "Pakistan (PKR)",
        native_label: Some("پاکستان (PKR)"),
        coins: &[
            Coin { name: "1 Rupee", native_name: Some("١ روپیہ"), diameter_mm: 20.5, currency: "PKR", country: "Pakistan", value: "₨1" },
            Coin { name: "2 Rupees", native_name: Some("٢ روپیہ"), diameter_mm: 23.5, currency: "PKR", country: "Pakistan", value: "₨2" },
            Coin { name: "5 Rupees", native_name: Some("٥ روپیہ"), diameter_mm: 24.5, currency: "PKR", country: "Pakistan", value: "₨5" },
            Coin { name: "10 Rupees", native_name: Some("١٠ روپیہ"), diameter_mm: 27.0, currency: "PKR", country: "Pakistan", value: "₨10" },
        ],
    },
    CoinCategory {
        label: "Argentina (ARS)",
        native_label: None,
        coins: &[
            Coin { name: "1 Peso", native_name: None, diameter_mm: 23.0, currency: "ARS", country: "Argentina", value: "$1" },
            Coin { name: "2 Pesos", native_name: None, diameter_mm: 25.0, currency: "ARS", country: "Argentina", value: "$2" },
            Coin { name: "5 Pesos", native_name: None, diameter_mm: 24.5, currency: "ARS", country: "Argentina", value: "$5" },
            Coin { name: "10 Pesos", native_name: None, diameter_mm: 27.0, currency: "ARS", country: "Argentina", value: "$10" },
        ],
    },
    CoinCategory {
        label: "Chile (CLP)",
        native_label: None,
        coins: &[
            Coin { name: "10 Pesos", native_name: None, diameter_mm: 21.0, currency: "CLP", country: "Chile", value: "$10" },
            Coin { name: "50 Pesos", native_name: None, diameter_mm: 23.5, currency: "CLP", country: "Chile", value: "$50" },
            Coin { name: "100 Pesos", native_name: None, diameter_mm: 25.5, currency: "CLP", country: "Chile", value: "$100" },
            Coin { name: "500 Pesos", native_name: None, diameter_mm: 27.0, currency: "CLP", country: "Chile", value: "$500" },
        ],
    },
    CoinCategory {
        label: "Colombia (COP)",
        native_label: None,
        coins: &[
            Coin { name: "50 Pesos", native_name: None, diameter_mm: 18.0, currency: "COP", country: "Colombia", value: "$50" },
            Coin { name: "100 Pesos", native_name: None, diameter_mm: 21.0, currency: "COP", country: "Colombia", value: "$100" },
            Coin { name: "200 Pesos", native_name: None, diameter_mm: 23.0, currency: "COP", country: "Colombia", value: "$200" },
            Coin { name: "500 Pesos", native_name: None, diameter_mm: 25.0, currency: "COP", country: "Colombia", value: "$500" },
            Coin { name: "1000 Pesos", native_name: None, diameter_mm: 27.0, currency: "COP", country: "Colombia", value: "$1,000" },
        ],
    },
    CoinCategory {
        label: "Peru (PEN)",
        native_label: Some("Perú (PEN)"),
        coins: &[
            Coin { name: "10 Céntimos", native_name: None, diameter_mm: 17.5, currency: "PEN", country: "Peru", value: "S/0.10" },
            Coin { name: "20 Céntimos", native_name: None, diameter_mm: 20.0, currency: "PEN", country: "Peru", value: "S/0.20" },
            Coin { name: "50 Céntimos", native_name: None, diameter_mm: 22.0, currency: "PEN", country: "Peru", value: "S/0.50" },
            Coin { name: "1 Sol", native_name: None, diameter_mm: 24.5, currency: "PEN", country: "Peru", value: "S/1" },
            Coin { name: "2 Soles", native_name: None, diameter_mm: 26.0, currency: "PEN", country: "Peru", value: "S/2" },
            Coin { name: "5 Soles", native_name: None, diameter_mm: 28.0, currency: "PEN", country: "Peru", value: "S/5" },
        ],
    },
    CoinCategory {
        label: "Morocco (MAD)",
        native_label: Some("المغرب (MAD)"),
        coins: &[
            Coin { name: "10 Santimat", native_name: Some("١٠ سنتيم"), diameter_mm: 17.0, currency: "MAD", country: "Morocco", value: "10¢" },
            Coin { name: "20 Santimat", native_name: Some("٢٠ سنتيم"), diameter_mm: 20.0, currency: "MAD", country: "Morocco", value: "20¢" },
            Coin { name: "1/2 Dirham", native_name: Some("½ درهم"), diameter_mm: 18.0, currency: "MAD", country: "Morocco", value: "½DH" },
            Coin { name: "1 Dirham", native_name: Some("١ درهم"), diameter_mm: 23.0, currency: "MAD", country: "Morocco", value: "1DH" },
            Coin { name: "2 Dirhams", native_name: Some("٢ درهم"), diameter_mm: 24.5, currency: "MAD", country: "Morocco", value: "2DH" },
            Coin { name: "5 Dirhams", native_name: Some("٥ درهم"), diameter_mm: 26.0, currency: "MAD", country: "Morocco", value: "5DH" },
            Coin { name: "10 Dirhams", native_name: Some("١٠ درهم"), diameter_mm: 28.0, currency: "MAD", country: "Morocco", value: "10DH" },
        ],
    },
    CoinCategory {
        label: "Ghana (GHS)",
        native_label: None,
        coins: &[
            Coin { name: "5 Pesewas", native_name: None, diameter_mm: 18.0, currency: "GHS", country: "Ghana", value: "5p" },
            Coin { name: "10 Pesewas", native_name: None, diameter_mm: 20.0, currency: "GHS", country: "Ghana", value: "10p" },
            Coin { name: "20 Pesewas", native_name: None, diameter_mm: 22.0, currency: "GHS", country: "Ghana", value: "20p" },
            Coin { name: "50 Pesewas", native_name: None, diameter_mm: 24.0, currency: "GHS", country: "Ghana", value: "50p" },
            Coin { name: "1 Cedi", native_name: None, diameter_mm: 26.0, currency: "GHS", country: "Ghana", value: "GH₵1" },
            Coin { name: "2 Cedis", native_name: None, diameter_mm: 27.5, currency: "GHS", country: "Ghana", value: "GH₵2" },
        ],
    },
    CoinCategory {
        label: "Tanzania (TZS)",
        native_label: None,
        coins: &[
            Coin { name: "50 Shillings", native_name: None, diameter_mm: 21.0, currency: "TZS", country: "Tanzania", value: "TSh 50" },
            Coin { name: "100 Shillings", native_name: None, diameter_mm: 23.5, currency: "TZS", country: "Tanzania", value: "TSh 100" },
            Coin { name: "200 Shillings", native_name: None, diameter_mm: 26.0, currency: "TZS", country: "Tanzania", value: "TSh 200" },
            Coin { name: "500 Shillings", native_name: None, diameter_mm: 27.5, currency: "TZS", country: "Tanzania", value: "TSh 500" },
        ],
    },
    CoinCategory {
        label: "Uganda (UGX)",
        native_label: None,
        coins: &[
            Coin { name: "50 Shillings", native_name: None, diameter_mm: 19.0, currency: "UGX", country: "Uganda", value: "USh 50" },
            Coin { name: "100 Shillings", native_name: None, diameter_mm: 21.5, currency: "UGX", country: "Uganda", value: "USh 100" },
            Coin { name: "200 Shillings", native_name: None, diameter_mm: 23.5, currency: "UGX", country: "Uganda", value: "USh 200" },
            Coin { name: "500 Shillings", native_name: None, diameter_mm: 26.0, currency: "UGX", country: "Uganda", value: "USh 500" },
            Coin { name: "1000 Shillings", native_name: None, diameter_mm: 28.0, currency: "UGX", country: "Uganda", value: "USh 1,000" },
        ],
    },
    CoinCategory {
        label: "Ethiopia (ETB)",
        native_label: Some("ኢትዮጵያ (ETB)"),
        coins: &[
            Coin { name: "1 Santim", native_name: None, diameter_mm: 17.0, currency: "ETB", country: "Ethiopia", value: "1¢" },
            Coin { name: "5 Santim", native_name: None, diameter_mm: 19.0, currency: "ETB", country: "Ethiopia", value: "5¢" },
            Coin { name: "10 Santim", native_name: None, diameter_mm: 21.0, currency: "ETB", country: "Ethiopia", value: "10¢" },
            Coin { name: "25 Santim", native_name: None, diameter_mm: 23.5, currency: "ETB", country: "Ethiopia", value: "25¢" },
            Coin { name: "50 Santim", native_name: None, diameter_mm: 25.5, currency: "ETB", country: "Ethiopia", value: "50¢" },
            Coin { name: "1 Birr", native_name: None, diameter_mm: 27.0, currency: "ETB", country: "Ethiopia", value: "Br1" },
        ],
    },
    CoinCategory {
        label: "Nepal (NPR)",
        native_label: Some("नेपाल (NPR)"),
        coins: &[
            Coin { name: "1 Rupee", native_name: Some("१ रुपैयाँ"), diameter_mm: 21.0, currency: "NPR", country: "Nepal", value: "Rs1" },
            Coin { name: "2 Rupees", native_name: Some("२ रुपैयाँ"), diameter_mm: 23.0, currency: "NPR", country: "Nepal", value: "Rs2" },
            Coin { name: "5 Rupees", native_name: Some("५ रुपैयाँ"), diameter_mm: 24.5, currency: "NPR", country: "Nepal", value: "Rs5" },
            Coin { name: "10 Rupees", native_name: Some("१० रुपैयाँ"), diameter_mm: 26.5, currency: "NPR", country: "Nepal", value: "Rs10" },
        ],
    },
    CoinCategory {
        label: "Sri Lanka (LKR)",
        native_label: Some("ශ්‍රී ලංකා (LKR)"),
        coins: &[
            Coin { name: "1 Rupee", native_name: None, diameter_mm: 22.0, currency: "LKR", country: "Sri Lanka", value: "Rs1" },
            Coin { name: "2 Rupees", native_name: None, diameter_mm: 24.0, currency: "LKR", country: "Sri Lanka", value: "Rs2" },
            Coin { name: "5 Rupees", native_name: None, diameter_mm: 25.5, currency: "LKR", country: "Sri Lanka", value: "Rs5" },
            Coin { name: "10 Rupees", native_name: None, diameter_mm: 27.0, currency: "LKR", country: "Sri Lanka", value: "Rs10" },
        ],
    },
    CoinCategory {
        label: "Malaysia (MYR)",
        native_label: None,
        coins: &[
            Coin { name: "5 Sen", native_name: None, diameter_mm: 16.26, currency: "MYR", country: "Malaysia", value: "RM0.05" },
            Coin { name: "10 Sen", native_name: None, diameter_mm: 18.80, currency: "MYR", country: "Malaysia", value: "RM0.10" },
            Coin { name: "20 Sen", native_name: None, diameter_mm: 20.60, currency: "MYR", country: "Malaysia", value: "RM0.20" },
            Coin { name: "50 Sen", native_name: None, diameter_mm: 24.20, currency: "MYR", country: "Malaysia", value: "RM0.50" },
        ],
    },
    CoinCategory {
        label: "UAE (AED)",
        native_label: Some("الإمارات (AED)"),
        coins: &[
            Coin { name: "25 Fils", native_name: Some("٢٥ فلس"), diameter_mm: 18.0, currency: "AED", country: "UAE", value: "25f" },
            Coin { name: "50 Fils", native_name: Some("٥٠ فلس"), diameter_mm: 20.0, currency: "AED", country: "UAE", value: "50f" },
            Coin { name: "1 Dirham", native_name: Some("١ درهم"), diameter_mm: 24.0, currency: "AED", country: "UAE", value: "AED1" },
        ],
    },
    CoinCategory {
        label: "Saudi Arabia (SAR)",
        native_label: Some("السعودية (SAR)"),
        coins: &[
            Coin { name: "5 Halala", native_name: Some("٥ هللة"), diameter_mm: 17.0, currency: "SAR", country: "Saudi Arabia", value: "5h" },
            Coin { name: "10 Halala", native_name: Some("١٠ هللة"), diameter_mm: 20.0, currency: "SAR", country: "Saudi Arabia", value: "10h" },
            Coin { name: "25 Halala", native_name: Some("٢٥ هللة"), diameter_mm: 20.0, currency: "SAR", country: "Saudi Arabia", value: "25h" },
            Coin { name: "50 Halala", native_name: Some("٥٠ هللة"), diameter_mm: 24.0, currency: "SAR", country: "Saudi Arabia", value: "50h" },
            Coin { name: "1 Riyal", native_name: Some("١ ريال"), diameter_mm: 26.0, currency: "SAR", country: "Saudi Arabia", value: "SR1" },
            Coin { name: "2 Riyals", native_name: Some("٢ ريال"), diameter_mm: 27.5, currency: "SAR", country: "Saudi Arabia", value: "SR2" },
        ],
    },
    CoinCategory {
        label: "Israel (ILS)",
        native_label: Some("ישראל (ILS)"),
        coins: &[
            Coin { name: "10 Agorot", native_name: Some("10 אגורות"), diameter_mm: 18.0, currency: "ILS", country: "Israel", value: "10a" },
            Coin { name: "1/2 Shekel", native_name: Some("½ שקל"), diameter_mm: 20.5, currency: "ILS", country: "Israel", value: "½₪" },
            Coin { name: "1 Shekel", native_name: Some("1 שקל"), diameter_mm: 22.0, currency: "ILS", country: "Israel", value: "₪1" },
            Coin { name: "2 Shekels", native_name: Some("2 שקלים"), diameter_mm: 24.0, currency: "ILS", country: "Israel", value: "₪2" },
            Coin { name: "5 Shekels", native_name: Some("5 שקלים"), diameter_mm: 26.0, currency: "ILS", country: "Israel", value: "₪5" },
            Coin { name: "10 Shekels", native_name: Some("10 שקלים"), diameter_mm: 28.0, currency: "ILS", country: "Israel", value: "₪10" },
        ],
    },
    CoinCategory {
        label: "Jordan (JOD)",
        native_label: Some("الأردن (JOD)"),
        coins: &[
            Coin { name: "5 Piastres", native_name: Some("٥ قرش"), diameter_mm: 16.5, currency: "JOD", country: "Jordan", value: "5p" },
            Coin { name: "10 Piastres", native_name: Some("١٠ قرش"), diameter_mm: 19.0, currency: "JOD", country: "Jordan", value: "10p" },
            Coin { name: "1/4 Dinar", native_name: Some("¼ دينار"), diameter_mm: 24.0, currency: "JOD", country: "Jordan", value: "¼JD" },
            Coin { name: "1/2 Dinar", native_name: Some("½ دينار"), diameter_mm: 28.0, currency: "JOD", country: "Jordan", value: "½JD" },
        ],
    },
    CoinCategory {
        label: "Myanmar (MMK)",
        native_label: Some("မြန်မာ (MMK)"),
        coins: &[
            Coin { name: "50 Pyas", native_name: None, diameter_mm: 19.0, currency: "MMK", country: "Myanmar", value: "50p" },
            Coin { name: "100 Kyats", native_name: None, diameter_mm: 23.0, currency: "MMK", country: "Myanmar", value: "K100" },
        ],
    },
    CoinCategory {
        label: "Cambodia (KHR)",
        native_label: Some("កម្ពុជា (KHR)"),
        coins: &[
            Coin { name: "50 Riels", native_name: None, diameter_mm: 17.0, currency: "KHR", country: "Cambodia", value: "៛50" },
            Coin { name: "100 Riels", native_name: None, diameter_mm: 19.0, currency: "KHR", country: "Cambodia", value: "៛100" },
            Coin { name: "200 Riels", native_name: None, diameter_mm: 21.0, currency: "KHR", country: "Cambodia", value: "៛200" },
            Coin { name: "500 Riels", native_name: None, diameter_mm: 24.0, currency: "KHR", country: "Cambodia", value: "៛500" },
        ],
    },
    CoinCategory {
        label: "Zambia (ZMW)",
        native_label: None,
        coins: &[
            Coin { name: "5 Ngwee", native_name: None, diameter_mm: 18.0, currency: "ZMW", country: "Zambia", value: "5n" },
            Coin { name: "10 Ngwee", native_name: None, diameter_mm: 20.0, currency: "ZMW", country: "Zambia", value: "10n" },
            Coin { name: "50 Ngwee", native_name: None, diameter_mm: 22.0, currency: "ZMW", country: "Zambia", value: "50n" },
            Coin { name: "1 Kwacha", native_name: None, diameter_mm: 24.0, currency: "ZMW", country: "Zambia", value: "K1" },
        ],
    },
    CoinCategory {
        label: "Zimbabwe (ZWL)",
        native_label: None,
        coins: &[
            Coin { name: "1 Dollar", native_name: None, diameter_mm: 22.0, currency: "ZWL", country: "Zimbabwe", value: "$1" },
            Coin { name: "5 Dollars", native_name: None, diameter_mm: 25.0, currency: "ZWL", country: "Zimbabwe", value: "$5" },
        ],
    },
    CoinCategory {
        label: "Botswana (BWP)",
        native_label: None,
        coins: &[
            Coin { name: "5 Thebe", native_name: None, diameter_mm: 17.0, currency: "BWP", country: "Botswana", value: "5t" },
            Coin { name: "10 Thebe", native_name: None, diameter_mm: 19.0, currency: "BWP", country: "Botswana", value: "10t" },
            Coin { name: "25 Thebe", native_name: None, diameter_mm: 21.0, currency: "BWP", country: "Botswana", value: "25t" },
            Coin { name: "50 Thebe", native_name: None, diameter_mm: 23.0, currency: "BWP", country: "Botswana", value: "50t" },
            Coin { name: "1 Pula", native_name: None, diameter_mm: 25.0, currency: "BWP", country: "Botswana", value: "P1" },
            Coin { name: "2 Pula", native_name: None, diameter_mm: 27.0, currency: "BWP", country: "Botswana", value: "P2" },
            Coin { name: "5 Pula", native_name: None, diameter_mm: 28.5, currency: "BWP", country: "Botswana", value: "P5" },
        ],
    },
    CoinCategory {
        label: "Jamaica (JMD)",
        native_label: None,
        coins: &[
            Coin { name: "1 Dollar", native_name: None, diameter_mm: 20.5, currency: "JMD", country: "Jamaica", value: "$1" },
            Coin { name: "5 Dollars", native_name: None, diameter_mm: 23.0, currency: "JMD", country: "Jamaica", value: "$5" },
            Coin { name: "10 Dollars", native_name: None, diameter_mm: 24.5, currency: "JMD", country: "Jamaica", value: "$10" },
            Coin { name: "20 Dollars", native_name: None, diameter_mm: 27.0, currency: "JMD", country: "Jamaica", value: "$20" },
        ],
    },
    CoinCategory {
        label: "Haiti (HTG)",
        native_label: Some("Haïti (HTG)"),
        coins: &[
            Coin { name: "50 Centimes", native_name: None, diameter_mm: 19.0, currency: "HTG", country: "Haiti", value: "50c" },
            Coin { name: "1 Gourde", native_name: None, diameter_mm: 24.0, currency: "HTG", country: "Haiti", value: "G1" },
            Coin { name: "5 Gourdes", native_name: None, diameter_mm: 27.0, currency: "HTG", country: "Haiti", value: "G5" },
        ],
    },
    CoinCategory {
        label: "Bolivia (BOB)",
        native_label: None,
        coins: &[
            Coin { name: "10 Centavos", native_name: None, diameter_mm: 17.0, currency: "BOB", country: "Bolivia", value: "Bs0.10" },
            Coin { name: "20 Centavos", native_name: None, diameter_mm: 19.0, currency: "BOB", country: "Bolivia", value: "Bs0.20" },
            Coin { name: "50 Centavos", native_name: None, diameter_mm: 21.0, currency: "BOB", country: "Bolivia", value: "Bs0.50" },
            Coin { name: "1 Boliviano", native_name: None, diameter_mm: 23.0, currency: "BOB", country: "Bolivia", value: "Bs1" },
            Coin { name: "2 Bolivianos", native_name: None, diameter_mm: 25.5, currency: "BOB", country: "Bolivia", value: "Bs2" },
            Coin { name: "5 Bolivianos", native_name: None, diameter_mm: 27.5, currency: "BOB", country: "Bolivia", value: "Bs5" },
        ],
    },
    CoinCategory {
        label: "Nicaragua (NIO)",
        native_label: None,
        coins: &[
            Coin { name: "10 Centavos", native_name: None, diameter_mm: 17.5, currency: "NIO", country: "Nicaragua", value: "C$0.10" },
            Coin { name: "25 Centavos", native_name: None, diameter_mm: 19.5, currency: "NIO", country: "Nicaragua", value: "C$0.25" },
            Coin { name: "50 Centavos", native_name: None, diameter_mm: 21.5, currency: "NIO", country: "Nicaragua", value: "C$0.50" },
            Coin { name: "1 Córdoba", native_name: None, diameter_mm: 24.0, currency: "NIO", country: "Nicaragua", value: "C$1" },
            Coin { name: "5 Córdobas", native_name: None, diameter_mm: 26.5, currency: "NIO", country: "Nicaragua", value: "C$5" },
        ],
    },
    CoinCategory {
        label: "Honduras (HNL)",
        native_label: None,
        coins: &[
            Coin { name: "5 Centavos", native_name: None, diameter_mm: 17.0, currency: "HNL", country: "Honduras", value: "L0.05" },
            Coin { name: "10 Centavos", native_name: None, diameter_mm: 19.0, currency: "HNL", country: "Honduras", value: "L0.10" },
            Coin { name: "20 Centavos", native_name: None, diameter_mm: 21.0, currency: "HNL", country: "Honduras", value: "L0.20" },
            Coin { name: "50 Centavos", native_name: None, diameter_mm: 23.0, currency: "HNL", country: "Honduras", value: "L0.50" },
        ],
    },
    CoinCategory {
        label: "Algeria (DZD)",
        native_label: Some("الجزائر (DZD)"),
        coins: &[
            Coin { name: "5 Dinars", native_name: Some("٥ دينار"), diameter_mm: 24.0, currency: "DZD", country: "Algeria", value: "DA5" },
            Coin { name: "10 Dinars", native_name: Some("١٠ دينار"), diameter_mm: 26.0, currency: "DZD", country: "Algeria", value: "DA10" },
            Coin { name: "20 Dinars", native_name: Some("٢٠ دينار"), diameter_mm: 27.0, currency: "DZD", country: "Algeria", value: "DA20" },
            Coin { name: "50 Dinars", native_name: Some("٥٠ دينار"), diameter_mm: 28.5, currency: "DZD", country: "Algeria", value: "DA50" },
            Coin { name: "100 Dinars", native_name: Some("١٠٠ دينار"), diameter_mm: 30.0, currency: "DZD", country: "Algeria", value: "DA100" },
        ],
    },
    CoinCategory {
        label: "Tunisia (TND)",
        native_label: Some("تونس (TND)"),
        coins: &[
            Coin { name: "5 Millimes", native_name: Some("٥ مليم"), diameter_mm: 16.0, currency: "TND", country: "Tunisia", value: "5m" },
            Coin { name: "10 Millimes", native_name: Some("١٠ مليم"), diameter_mm: 18.0, currency: "TND", country: "Tunisia", value: "10m" },
            Coin { name: "20 Millimes", native_name: Some("٢٠ مليم"), diameter_mm: 20.0, currency: "TND", country: "Tunisia", value: "20m" },
            Coin { name: "50 Millimes", native_name: Some("٥٠ مليم"), diameter_mm: 22.0, currency: "TND", country: "Tunisia", value: "50m" },
            Coin { name: "1/2 Dinar", native_name: Some("½ دينار"), diameter_mm: 24.0, currency: "TND", country: "Tunisia", value: "½D" },
            Coin { name: "1 Dinar", native_name: Some("١ دينار"), diameter_mm: 26.0, currency: "TND", country: "Tunisia", value: "1D" },
        ],
    },
    CoinCategory {
        label: "Senegal (XOF)",
        native_label: Some("Sénégal (XOF)"),
        coins: &[
            Coin { name: "1 Franc", native_name: None, diameter_mm: 16.0, currency: "XOF", country: "Senegal", value: "1F" },
            Coin { name: "5 Francs", native_name: None, diameter_mm: 18.0, currency: "XOF", country: "Senegal", value: "5F" },
            Coin { name: "10 Francs", native_name: None, diameter_mm: 20.0, currency: "XOF", country: "Senegal", value: "10F" },
            Coin { name: "25 Francs", native_name: None, diameter_mm: 22.0, currency: "XOF", country: "Senegal", value: "25F" },
            Coin { name: "50 Francs", native_name: None, diameter_mm: 24.0, currency: "XOF", country: "Senegal", value: "50F" },
            Coin { name: "100 Francs", native_name: None, diameter_mm: 26.0, currency: "XOF", country: "Senegal", value: "100F" },
            Coin { name: "250 Francs", native_name: None, diameter_mm: 28.0, currency: "XOF", country: "Senegal", value: "250F" },
            Coin { name: "500 Francs", native_name: None, diameter_mm: 29.5, currency: "XOF", country: "Senegal", value: "500F" },
        ],
    },
    CoinCategory {
        label: "Ivory Coast (XOF)",
        native_label: Some("Côte d'Ivoire (XOF)"),
        coins: &[
            Coin { name: "10 Francs", native_name: None, diameter_mm: 20.0, currency: "XOF", country: "Ivory Coast", value: "10F" },
            Coin { name: "25 Francs", native_name: None, diameter_mm: 22.0, currency: "XOF", country: "Ivory Coast", value: "25F" },
            Coin { name: "50 Francs", native_name: None, diameter_mm: 24.0, currency: "XOF", country: "Ivory Coast", value: "50F" },
            Coin { name: "100 Francs", native_name: None, diameter_mm: 26.0, currency: "XOF", country: "Ivory Coast", value: "100F" },
            Coin { name: "250 Francs", native_name: None, diameter_mm: 28.0, currency: "XOF", country: "Ivory Coast", value: "250F" },
        ],
    },
    CoinCategory {
        label: "Cameroon (XAF)",
        native_label: Some("Cameroun (XAF)"),
        coins: &[
            Coin { name: "1 Franc", native_name: None, diameter_mm: 16.0, currency: "XAF", country: "Cameroon", value: "1F" },
            Coin { name: "2 Francs", native_name: None, diameter_mm: 17.0, currency: "XAF", country: "Cameroon", value: "2F" },
            Coin { name: "5 Francs", native_name: None, diameter_mm: 18.0, currency: "XAF", country: "Cameroon", value: "5F" },
            Coin { name: "10 Francs", native_name: None, diameter_mm: 20.0, currency: "XAF", country: "Cameroon", value: "10F" },
            Coin { name: "25 Francs", native_name: None, diameter_mm: 22.0, currency: "XAF", country: "Cameroon", value: "25F" },
            Coin { name: "50 Francs", native_name: None, diameter_mm: 24.0, currency: "XAF", country: "Cameroon", value: "50F" },
            Coin { name: "100 Francs", native_name: None, diameter_mm: 26.0, currency: "XAF", country: "Cameroon", value: "100F" },
        ],
    },
    CoinCategory {
        label: "Mozambique (MZN)",
        native_label: Some("Moçambique (MZN)"),
        coins: &[
            Coin { name: "50 Centavos", native_name: None, diameter_mm: 18.0, currency: "MZN", country: "Mozambique", value: "50c" },
            Coin { name: "1 Metical", native_name: None, diameter_mm: 20.0, currency: "MZN", country: "Mozambique", value: "1MT" },
            Coin { name: "2 Meticais", native_name: None, diameter_mm: 22.0, currency: "MZN", country: "Mozambique", value: "2MT" },
            Coin { name: "5 Meticais", native_name: None, diameter_mm: 24.0, currency: "MZN", country: "Mozambique", value: "5MT" },
            Coin { name: "10 Meticais", native_name: None, diameter_mm: 26.0, currency: "MZN", country: "Mozambique", value: "10MT" },
        ],
    },
    CoinCategory {
        label: "Rwanda (RWF)",
        native_label: None,
        coins: &[
            Coin { name: "1 Franc", native_name: None, diameter_mm: 19.0, currency: "RWF", country: "Rwanda", value: "1F" },
            Coin { name: "5 Francs", native_name: None, diameter_mm: 21.0, currency: "RWF", country: "Rwanda", value: "5F" },
            Coin { name: "10 Francs", native_name: None, diameter_mm: 23.0, currency: "RWF", country: "Rwanda", value: "10F" },
            Coin { name: "20 Francs", native_name: None, diameter_mm: 25.0, currency: "RWF", country: "Rwanda", value: "20F" },
            Coin { name: "50 Francs", native_name: None, diameter_mm: 27.0, currency: "RWF", country: "Rwanda", value: "50F" },
            Coin { name: "100 Francs", native_name: None, diameter_mm: 28.5, currency: "RWF", country: "Rwanda", value: "100F" },
        ],
    },
    CoinCategory {
        label: "Malawi (MWK)",
        native_label: None,
        coins: &[
            Coin { name: "1 Tambala", native_name: None, diameter_mm: 17.0, currency: "MWK", country: "Malawi", value: "1t" },
            Coin { name: "2 Tambala", native_name: None, diameter_mm: 19.0, currency: "MWK", country: "Malawi", value: "2t" },
            Coin { name: "5 Tambala", native_name: None, diameter_mm: 21.0, currency: "MWK", country: "Malawi", value: "5t" },
            Coin { name: "10 Tambala", native_name: None, diameter_mm: 23.0, currency: "MWK", country: "Malawi", value: "10t" },
        ],
    },
    CoinCategory {
        label: "Mauritius (MUR)",
        native_label: None,
        coins: &[
            Coin { name: "20 Cents", native_name: None, diameter_mm: 18.5, currency: "MUR", country: "Mauritius", value: "20c" },
            Coin { name: "1 Rupee", native_name: None, diameter_mm: 23.0, currency: "MUR", country: "Mauritius", value: "Rs1" },
            Coin { name: "5 Rupees", native_name: None, diameter_mm: 26.5, currency: "MUR", country: "Mauritius", value: "Rs5" },
            Coin { name: "10 Rupees", native_name: None, diameter_mm: 28.0, currency: "MUR", country: "Mauritius", value: "Rs10" },
            Coin { name: "20 Rupees", native_name: None, diameter_mm: 29.5, currency: "MUR", country: "Mauritius", value: "Rs20" },
        ],
    },
    CoinCategory {
        label: "Laos (LAK)",
        native_label: Some("ລາວ (LAK)"),
        coins: &[
            Coin { name: "10 Att", native_name: None, diameter_mm: 16.0, currency: "LAK", country: "Laos", value: "10a" },
            Coin { name: "20 Att", native_name: None, diameter_mm: 18.0, currency: "LAK", country: "Laos", value: "20a" },
            Coin { name: "50 Att", native_name: None, diameter_mm: 20.0, currency: "LAK", country: "Laos", value: "50a" },
        ],
    },
    CoinCategory {
        label: "Mongolia (MNT)",
        native_label: Some("Монгол (MNT)"),
        coins: &[
            Coin { name: "20 Möngö", native_name: Some("20 мөнгө"), diameter_mm: 18.0, currency: "MNT", country: "Mongolia", value: "₮0.20" },
            Coin { name: "50 Möngö", native_name: Some("50 мөнгө"), diameter_mm: 20.0, currency: "MNT", country: "Mongolia", value: "₮0.50" },
            Coin { name: "100 Tögrög", native_name: Some("100 төгрөг"), diameter_mm: 23.0, currency: "MNT", country: "Mongolia", value: "₮100" },
            Coin { name: "200 Tögrög", native_name: Some("200 төгрөг"), diameter_mm: 25.0, currency: "MNT", country: "Mongolia", value: "₮200" },
            Coin { name: "500 Tögrög", native_name: Some("500 төгрөг"), diameter_mm: 27.0, currency: "MNT", country: "Mongolia", value: "₮500" },
        ],
    },
    CoinCategory {
        label: "Kazakhstan (KZT)",
        native_label: Some("Қазақстан (KZT)"),
        coins: &[
            Coin { name: "1 Tenge", native_name: Some("1 теңге"), diameter_mm: 15.5, currency: "KZT", country: "Kazakhstan", value: "₸1" },
            Coin { name: "2 Tenge", native_name: Some("2 теңге"), diameter_mm: 17.5, currency: "KZT", country: "Kazakhstan", value: "₸2" },
            Coin { name: "5 Tenge", native_name: Some("5 теңге"), diameter_mm: 19.5, currency: "KZT", country: "Kazakhstan", value: "₸5" },
            Coin { name: "10 Tenge", native_name: Some("10 теңге"), diameter_mm: 21.5, currency: "KZT", country: "Kazakhstan", value: "₸10" },
            Coin { name: "20 Tenge", native_name: Some("20 теңге"), diameter_mm: 23.5, currency: "KZT", country: "Kazakhstan", value: "₸20" },
            Coin { name: "50 Tenge", native_name: Some("50 теңге"), diameter_mm: 24.5, currency: "KZT", country: "Kazakhstan", value: "₸50" },
            Coin { name: "100 Tenge", native_name: Some("100 теңге"), diameter_mm: 26.5, currency: "KZT", country: "Kazakhstan", value: "₸100" },
        ],
    },
    CoinCategory {
        label: "Uzbekistan (UZS)",
        native_label: Some("Ўзбекистон (UZS)"),
        coins: &[
            Coin { name: "25 Som", native_name: Some("25 сўм"), diameter_mm: 18.0, currency: "UZS", country: "Uzbekistan", value: "25s" },
            Coin { name: "50 Som", native_name: Some("50 сўм"), diameter_mm: 20.0, currency: "UZS", country: "Uzbekistan", value: "50s" },
            Coin { name: "100 Som", native_name: Some("100 сўм"), diameter_mm: 22.0, currency: "UZS", country: "Uzbekistan", value: "100s" },
        ],
    },
    CoinCategory {
        label: "Kyrgyzstan (KGS)",
        native_label: Some("Кыргызстан (KGS)"),
        coins: &[
            Coin { name: "1 Som", native_name: Some("1 сом"), diameter_mm: 18.5, currency: "KGS", country: "Kyrgyzstan", value: "1с" },
            Coin { name: "3 Som", native_name: Some("3 сом"), diameter_mm: 20.5, currency: "KGS", country: "Kyrgyzstan", value: "3с" },
            Coin { name: "5 Som", native_name: Some("5 сом"), diameter_mm: 22.5, currency: "KGS", country: "Kyrgyzstan", value: "5с" },
            Coin { name: "10 Som", native_name: Some("10 сом"), diameter_mm: 24.5, currency: "KGS", country: "Kyrgyzstan", value: "10с" },
        ],
    },
    CoinCategory {
        label: "Armenia (AMD)",
        native_label: Some("Հայաստան (AMD)"),
        coins: &[
            Coin { name: "10 Dram", native_name: Some("10 դրամ"), diameter_mm: 18.0, currency: "AMD", country: "Armenia", value: "10֏" },
            Coin { name: "20 Dram", native_name: Some("20 դրամ"), diameter_mm: 20.0, currency: "AMD", country: "Armenia", value: "20֏" },
            Coin { name: "50 Dram", native_name: Some("50 դրամ"), diameter_mm: 22.0, currency: "AMD", country: "Armenia", value: "50֏" },
            Coin { name: "100 Dram", native_name: Some("100 դրամ"), diameter_mm: 24.0, currency: "AMD", country: "Armenia", value: "100֏" },
            Coin { name: "200 Dram", native_name: Some("200 դրամ"), diameter_mm: 26.0, currency: "AMD", country: "Armenia", value: "200֏" },
            Coin { name: "500 Dram", native_name: Some("500 դրամ"), diameter_mm: 28.0, currency: "AMD", country: "Armenia", value: "500֏" },
        ],
    },
    CoinCategory {
        label: "Georgia (GEL)",
        native_label: Some("საქართველო (GEL)"),
        coins: &[
            Coin { name: "1 Tetri", native_name: Some("1 თეთრი"), diameter_mm: 16.0, currency: "GEL", country: "Georgia", value: "1t" },
            Coin { name: "2 Tetri", native_name: Some("2 თეთრი"), diameter_mm: 17.5, currency: "GEL", country: "Georgia", value: "2t" },
            Coin { name: "5 Tetri", native_name: Some("5 თეთრი"), diameter_mm: 19.0, currency: "GEL", country: "Georgia", value: "5t" },
            Coin { name: "10 Tetri", native_name: Some("10 თეთრი"), diameter_mm: 20.5, currency: "GEL", country: "Georgia", value: "10t" },
            Coin { name: "20 Tetri", native_name: Some("20 თეთრი"), diameter_mm: 22.0, currency: "GEL", country: "Georgia", value: "20t" },
            Coin { name: "50 Tetri", native_name: Some("50 თეთრი"), diameter_mm: 23.5, currency: "GEL", country: "Georgia", value: "50t" },
            Coin { name: "1 Lari", native_name: Some("1 ლარი"), diameter_mm: 25.0, currency: "GEL", country: "Georgia", value: "₾1" },
            Coin { name: "2 Lari", native_name: Some("2 ლარი"), diameter_mm: 27.0, currency: "GEL", country: "Georgia", value: "₾2" },
        ],
    },
    CoinCategory {
        label: "Ukraine (UAH)",
        native_label: Some("Україна (UAH)"),
        coins: &[
            Coin { name: "1 Hryvnia", native_name: Some("1 гривня"), diameter_mm: 20.0, currency: "UAH", country: "Ukraine", value: "₴1" },
            Coin { name: "2 Hryvni", native_name: Some("2 гривні"), diameter_mm: 22.0, currency: "UAH", country: "Ukraine", value: "₴2" },
            Coin { name: "5 Hryvyen", native_name: Some("5 гривень"), diameter_mm: 24.0, currency: "UAH", country: "Ukraine", value: "₴5" },
            Coin { name: "10 Hryvyen", native_name: Some("10 гривень"), diameter_mm: 26.0, currency: "UAH", country: "Ukraine", value: "₴10" },
        ],
    },
    CoinCategory {
        label: "Romania (RON)",
        native_label: Some("România (RON)"),
        coins: &[
            Coin { name: "1 Ban", native_name: None, diameter_mm: 16.0, currency: "RON", country: "Romania", value: "1b" },
            Coin { name: "5 Bani", native_name: None, diameter_mm: 18.0, currency: "RON", country: "Romania", value: "5b" },
            Coin { name: "10 Bani", native_name: None, diameter_mm: 18.75, currency: "RON", country: "Romania", value: "10b" },
            Coin { name: "50 Bani", native_name: None, diameter_mm: 23.75, currency: "RON", country: "Romania", value: "50b" },
        ],
    },
    CoinCategory {
        label: "Czech Republic (CZK)",
        native_label: Some("Česko (CZK)"),
        coins: &[
            Coin { name: "1 Koruna", native_name: None, diameter_mm: 20.0, currency: "CZK", country: "Czech Republic", value: "1Kč" },
            Coin { name: "2 Koruny", native_name: None, diameter_mm: 21.5, currency: "CZK", country: "Czech Republic", value: "2Kč" },
            Coin { name: "5 Korun", native_name: None, diameter_mm: 23.0, currency: "CZK", country: "Czech Republic", value: "5Kč" },
            Coin { name: "10 Korun", native_name: None, diameter_mm: 24.5, currency: "CZK", country: "Czech Republic", value: "10Kč" },
            Coin { name: "20 Korun", native_name: None, diameter_mm: 26.0, currency: "CZK", country: "Czech Republic", value: "20Kč" },
            Coin { name: "50 Korun", native_name: None, diameter_mm: 27.5, currency: "CZK", country: "Czech Republic", value: "50Kč" },
        ],
    },
    CoinCategory {
        label: "Hungary (HUF)",
        native_label: Some("Magyarország (HUF)"),
        coins: &[
            Coin { name: "5 Forint", native_name: None, diameter_mm: 21.2, currency: "HUF", country: "Hungary", value: "5Ft" },
            Coin { name: "10 Forint", native_name: None, diameter_mm: 24.8, currency: "HUF", country: "Hungary", value: "10Ft" },
            Coin { name: "20 Forint", native_name: None, diameter_mm: 26.3, currency: "HUF", country: "Hungary", value: "20Ft" },
            Coin { name: "50 Forint", native_name: None, diameter_mm: 27.4, currency: "HUF", country: "Hungary", value: "50Ft" },
            Coin { name: "100 Forint", native_name: None, diameter_mm: 23.8, currency: "HUF", country: "Hungary", value: "100Ft" },
            Coin { name: "200 Forint", native_name: None, diameter_mm: 28.4, currency: "HUF", country: "Hungary", value: "200Ft" },
        ],
    },
    CoinCategory {
        label: "Croatia (HRK)",
        native_label: Some("Hrvatska (HRK)"),
        coins: &[
            Coin { name: "1 Lipa", native_name: None, diameter_mm: 16.25, currency: "HRK", country: "Croatia", value: "1lp" },
            Coin { name: "2 Lipe", native_name: None, diameter_mm: 18.5, currency: "HRK", country: "Croatia", value: "2lp" },
            Coin { name: "5 Lipa", native_name: None, diameter_mm: 20.5, currency: "HRK", country: "Croatia", value: "5lp" },
            Coin { name: "10 Lipa", native_name: None, diameter_mm: 18.0, currency: "HRK", country: "Croatia", value: "10lp" },
            Coin { name: "20 Lipa", native_name: None, diameter_mm: 20.0, currency: "HRK", country: "Croatia", value: "20lp" },
            Coin { name: "50 Lipa", native_name: None, diameter_mm: 22.0, currency: "HRK", country: "Croatia", value: "50lp" },
            Coin { name: "1 Kuna", native_name: None, diameter_mm: 22.5, currency: "HRK", country: "Croatia", value: "1kn" },
            Coin { name: "2 Kune", native_name: None, diameter_mm: 24.0, currency: "HRK", country: "Croatia", value: "2kn" },
            Coin { name: "5 Kuna", native_name: None, diameter_mm: 26.5, currency: "HRK", country: "Croatia", value: "5kn" },
        ],
    },
    CoinCategory {
        label: "Costa Rica (CRC)",
        native_label: None,
        coins: &[
            Coin { name: "5 Colones", native_name: None, diameter_mm: 19.0, currency: "CRC", country: "Costa Rica", value: "₡5" },
            Coin { name: "10 Colones", native_name: None, diameter_mm: 20.5, currency: "CRC", country: "Costa Rica", value: "₡10" },
            Coin { name: "25 Colones", native_name: None, diameter_mm: 22.0, currency: "CRC", country: "Costa Rica", value: "₡25" },
            Coin { name: "50 Colones", native_name: None, diameter_mm: 24.0, currency: "CRC", country: "Costa Rica", value: "₡50" },
            Coin { name: "100 Colones", native_name: None, diameter_mm: 26.0, currency: "CRC", country: "Costa Rica", value: "₡100" },
            Coin { name: "500 Colones", native_name: None, diameter_mm: 28.0, currency: "CRC", country: "Costa Rica", value: "₡500" },
        ],
    },
    CoinCategory {
        label: "Panama (PAB)",
        native_label: Some("Panamá (PAB)"),
        coins: &[
            Coin { name: "1 Centésimo", native_name: None, diameter_mm: 17.0, currency: "PAB", country: "Panama", value: "¢1" },
            Coin { name: "5 Centésimos", native_name: None, diameter_mm: 19.0, currency: "PAB", country: "Panama", value: "¢5" },
            Coin { name: "10 Centésimos", native_name: None, diameter_mm: 21.0, currency: "PAB", country: "Panama", value: "¢10" },
            Coin { name: "25 Centésimos", native_name: None, diameter_mm: 24.26, currency: "PAB", country: "Panama", value: "¢25" },
            Coin { name: "50 Centésimos", native_name: None, diameter_mm: 30.61, currency: "PAB", country: "Panama", value: "¢50" },
        ],
    },
    CoinCategory {
        label: "Guatemala (GTQ)",
        native_label: None,
        coins: &[
            Coin { name: "1 Centavo", native_name: None, diameter_mm: 16.5, currency: "GTQ", country: "Guatemala", value: "1¢" },
            Coin { name: "5 Centavos", native_name: None, diameter_mm: 19.0, currency: "GTQ", country: "Guatemala", value: "5¢" },
            Coin { name: "10 Centavos", native_name: None, diameter_mm: 21.0, currency: "GTQ", country: "Guatemala", value: "10¢" },
            Coin { name: "25 Centavos", native_name: None, diameter_mm: 23.5, currency: "GTQ", country: "Guatemala", value: "25¢" },
            Coin { name: "50 Centavos", native_name: None, diameter_mm: 25.5, currency: "GTQ", country: "Guatemala", value: "50¢" },
            Coin { name: "1 Quetzal", native_name: None, diameter_mm: 27.5, currency: "GTQ", country: "Guatemala", value: "Q1" },
        ],
    },
    CoinCategory {
        label: "El Salvador (USD)",
        native_label: None,
        coins: &[
            Coin { name: "1 Centavo", native_name: None, diameter_mm: 17.0, currency: "USD", country: "El Salvador", value: "1¢" },
            Coin { name: "5 Centavos", native_name: None, diameter_mm: 19.0, currency: "USD", country: "El Salvador", value: "5¢" },
            Coin { name: "10 Centavos", native_name: None, diameter_mm: 21.0, currency: "USD", country: "El Salvador", value: "10¢" },
            Coin { name: "25 Centavos", native_name: None, diameter_mm: 24.26, currency: "USD", country: "El Salvador", value: "25¢" },
        ],
    },
    CoinCategory {
        label: "Paraguay (PYG)",
        native_label: None,
        coins: &[
            Coin { name: "50 Guaraníes", native_name: None, diameter_mm: 20.0, currency: "PYG", country: "Paraguay", value: "₲50" },
            Coin { name: "100 Guaraníes", native_name: None, diameter_mm: 22.0, currency: "PYG", country: "Paraguay", value: "₲100" },
            Coin { name: "500 Guaraníes", native_name: None, diameter_mm: 25.0, currency: "PYG", country: "Paraguay", value: "₲500" },
            Coin { name: "1000 Guaraníes", native_name: None, diameter_mm: 27.0, currency: "PYG", country: "Paraguay", value: "₲1,000" },
        ],
    },
    CoinCategory {
        label: "Uruguay (UYU)",
        native_label: None,
        coins: &[
            Coin { name: "1 Peso", native_name: None, diameter_mm: 20.0, currency: "UYU", country: "Uruguay", value: "$1" },
            Coin { name: "2 Pesos", native_name: None, diameter_mm: 22.0, currency: "UYU", country: "Uruguay", value: "$2" },
            Coin { name: "5 Pesos", native_name: None, diameter_mm: 24.0, currency: "UYU", country: "Uruguay", value: "$5" },
            Coin { name: "10 Pesos", native_name: None, diameter_mm: 26.0, currency: "UYU", country: "Uruguay", value: "$10" },
        ],
    },
    CoinCategory {
        label: "Ecuador (USD)",
        native_label: None,
        coins: &[
            Coin { name: "1 Centavo", native_name: None, diameter_mm: 16.0, currency: "USD", country: "Ecuador", value: "1¢" },
            Coin { name: "5 Centavos", native_name: None, diameter_mm: 18.0, currency: "USD", country: "Ecuador", value: "5¢" },
            Coin { name: "10 Centavos", native_name: None, diameter_mm: 19.0, currency: "USD", country: "Ecuador", value: "10¢" },
            Coin { name: "25 Centavos", native_name: None, diameter_mm: 24.26, currency: "USD", country: "Ecuador", value: "25¢" },
            Coin { name: "50 Centavos", native_name: None, diameter_mm: 27.0, currency: "USD", country: "Ecuador", value: "50¢" },
        ],
    },
    CoinCategory {
        label: "Venezuela (VES)",
        native_label: None,
        coins: &[
            Coin { name: "5 Céntimos", native_name: None, diameter_mm: 17.0, currency: "VES", country: "Venezuela", value: "Bs.S 0.05" },
            Coin { name: "10 Céntimos", native_name: None, diameter_mm: 19.0, currency: "VES", country: "Venezuela", value: "Bs.S 0.10" },
            Coin { name: "25 Céntimos", native_name: None, diameter_mm: 20.5, currency: "VES", country: "Venezuela", value: "Bs.S 0.25" },
            Coin { name: "50 Céntimos", native_name: None, diameter_mm: 22.0, currency: "VES", country: "Venezuela", value: "Bs.S 0.50" },
            Coin { name: "1 Bolívar", native_name: None, diameter_mm: 26.0, currency: "VES", country: "Venezuela", value: "Bs.S 1" },
        ],
    },
    CoinCategory {
        label: "Norway (NOK)",
        native_label: Some("Norge (NOK)"),
        coins: &[
            Coin { name: "1 Krone", native_name: None, diameter_mm: 21.0, currency: "NOK", country: "Norway", value: "1kr" },
            Coin { name: "5 Kroner", native_name: None, diameter_mm: 23.5, currency: "NOK", country: "Norway", value: "5kr" },
            Coin { name: "10 Kroner", native_name: None, diameter_mm: 24.5, currency: "NOK", country: "Norway", value: "10kr" },
            Coin { name: "20 Kroner", native_name: None, diameter_mm: 27.5, currency: "NOK", country: "Norway", value: "20kr" },
        ],
    },
    CoinCategory {
        label: "Sweden (SEK)",
        native_label: Some("Sverige (SEK)"),
        coins: &[
            Coin { name: "1 Krona", native_name: None, diameter_mm: 19.5, currency: "SEK", country: "Sweden", value: "1kr" },
            Coin { name: "2 Kronor", native_name: None, diameter_mm: 22.5, currency: "SEK", country: "Sweden", value: "2kr" },
            Coin { name: "5 Kronor", native_name: None, diameter_mm: 23.75, currency: "SEK", country: "Sweden", value: "5kr" },
            Coin { name: "10 Kronor", native_name: None, diameter_mm: 20.5, currency: "SEK", country: "Sweden", value: "10kr" },
        ],
    },
    CoinCategory {
        label: "Denmark (DKK)",
        native_label: Some("Danmark (DKK)"),
        coins: &[
            Coin { name: "50 Øre", native_name: None, diameter_mm: 18.0, currency: "DKK", country: "Denmark", value: "50ø" },
            Coin { name: "1 Krone", native_name: None, diameter_mm: 20.25, currency: "DKK", country: "Denmark", value: "1kr" },
            Coin { name: "2 Kroner", native_name: None, diameter_mm: 24.5, currency: "DKK", country: "Denmark", value: "2kr" },
            Coin { name: "5 Kroner", native_name: None, diameter_mm: 23.35, currency: "DKK", country: "Denmark", value: "5kr" },
            Coin { name: "10 Kroner", native_name: None, diameter_mm: 27.0, currency: "DKK", country: "Denmark", value: "10kr" },
            Coin { name: "20 Kroner", native_name: None, diameter_mm: 27.0, currency: "DKK", country: "Denmark", value: "20kr" },
        ],
    },
    CoinCategory {
        label: "Iceland (ISK)",
        native_label: Some("Ísland (ISK)"),
        coins: &[
            Coin { name: "1 Króna", native_name: None, diameter_mm: 18.0, currency: "ISK", country: "Iceland", value: "1kr" },
            Coin { name: "5 Krónur", native_name: None, diameter_mm: 20.5, currency: "ISK", country: "Iceland", value: "5kr" },
            Coin { name: "10 Krónur", native_name: None, diameter_mm: 22.5, currency: "ISK", country: "Iceland", value: "10kr" },
            Coin { name: "50 Krónur", native_name: None, diameter_mm: 25.0, currency: "ISK", country: "Iceland", value: "50kr" },
            Coin { name: "100 Krónur", native_name: None, diameter_mm: 27.5, currency: "ISK", country: "Iceland", value: "100kr" },
        ],
    },
    CoinCategory {
        label: "Iran (IRR)",
        native_label: Some("ایران (IRR)"),
        coins: &[
            Coin { name: "50 Rials", native_name: Some("٥٠ ریال"), diameter_mm: 18.0, currency: "IRR", country: "Iran", value: "50﷼" },
            Coin { name: "100 Rials", native_name: Some("١٠٠ ریال"), diameter_mm: 20.0, currency: "IRR", country: "Iran", value: "100﷼" },
            Coin { name: "250 Rials", native_name: Some("٢٥٠ ریال"), diameter_mm: 22.5, currency: "IRR", country: "Iran", value: "250﷼" },
            Coin { name: "500 Rials", native_name: Some("٥٠٠ ریال"), diameter_mm: 24.5, currency: "IRR", country: "Iran", value: "500﷼" },
            Coin { name: "1000 Rials", native_name: Some("١٠٠٠ ریال"), diameter_mm: 26.0, currency: "IRR", country: "Iran", value: "1000﷼" },
        ],
    },
    CoinCategory {
        label: "Iraq (IQD)",
        native_label: Some("العراق (IQD)"),
        coins: &[
            Coin { name: "25 Dinars", native_name: Some("٢٥ دينار"), diameter_mm: 18.0, currency: "IQD", country: "Iraq", value: "25ID" },
            Coin { name: "50 Dinars", native_name: Some("٥٠ دينار"), diameter_mm: 20.0, currency: "IQD", country: "Iraq", value: "50ID" },
            Coin { name: "100 Dinars", native_name: Some("١٠٠ دينار"), diameter_mm: 23.0, currency: "IQD", country: "Iraq", value: "100ID" },
            Coin { name: "250 Dinars", native_name: Some("٢٥٠ دينار"), diameter_mm: 26.0, currency: "IQD", country: "Iraq", value: "250ID" },
        ],
    },
    CoinCategory {
        label: "Afghanistan (AFN)",
        native_label: Some("افغانستان (AFN)"),
        coins: &[
            Coin { name: "1 Afghani", native_name: Some("١ افغانی"), diameter_mm: 20.0, currency: "AFN", country: "Afghanistan", value: "؋1" },
            Coin { name: "2 Afghanis", native_name: Some("٢ افغانی"), diameter_mm: 22.0, currency: "AFN", country: "Afghanistan", value: "؋2" },
            Coin { name: "5 Afghanis", native_name: Some("٥ افغانی"), diameter_mm: 24.0, currency: "AFN", country: "Afghanistan", value: "؋5" },
        ],
    },
    CoinCategory {
        label: "Yemen (YER)",
        native_label: Some("اليمن (YER)"),
        coins: &[
            Coin { name: "1 Rial", native_name: Some("١ ريال"), diameter_mm: 19.0, currency: "YER", country: "Yemen", value: "1﷼" },
            Coin { name: "5 Rials", native_name: Some("٥ ريال"), diameter_mm: 21.0, currency: "YER", country: "Yemen", value: "5﷼" },
            Coin { name: "10 Rials", native_name: Some("١٠ ريال"), diameter_mm: 23.5, currency: "YER", country: "Yemen", value: "10﷼" },
            Coin { name: "20 Rials", native_name: Some("٢٠ ريال"), diameter_mm: 26.0, currency: "YER", country: "Yemen", value: "20﷼" },
        ],
    },
    CoinCategory {
        label: "Oman (OMR)",
        native_label: Some("عمان (OMR)"),
        coins: &[
            Coin { name: "5 Baisa", native_name: Some("٥ بيسة"), diameter_mm: 17.0, currency: "OMR", country: "Oman", value: "5b" },
            Coin { name: "10 Baisa", native_name: Some("١٠ بيسة"), diameter_mm: 19.5, currency: "OMR", country: "Oman", value: "10b" },
            Coin { name: "25 Baisa", native_name: Some("٢٥ بيسة"), diameter_mm: 21.0, currency: "OMR", country: "Oman", value: "25b" },
            Coin { name: "50 Baisa", native_name: Some("٥٠ بيسة"), diameter_mm: 24.0, currency: "OMR", country: "Oman", value: "50b" },
        ],
    },
    CoinCategory {
        label: "Kuwait (KWD)",
        native_label: Some("الكويت (KWD)"),
        coins: &[
            Coin { name: "5 Fils", native_name: Some("٥ فلس"), diameter_mm: 17.5, currency: "KWD", country: "Kuwait", value: "5f" },
            Coin { name: "10 Fils", native_name: Some("١٠ فلس"), diameter_mm: 19.5, currency: "KWD", country: "Kuwait", value: "10f" },
            Coin { name: "20 Fils", native_name: Some("٢٠ فلس"), diameter_mm: 21.0, currency: "KWD", country: "Kuwait", value: "20f" },
            Coin { name: "50 Fils", native_name: Some("٥٠ فلس"), diameter_mm: 23.5, currency: "KWD", country: "Kuwait", value: "50f" },
            Coin { name: "100 Fils", native_name: Some("١٠٠ فلس"), diameter_mm: 26.0, currency: "KWD", country: "Kuwait", value: "100f" },
        ],
    },
    CoinCategory {
        label: "Qatar (QAR)",
        native_label: Some("قطر (QAR)"),
        coins: &[
            Coin { name: "1 Dirham", native_name: Some("١ درهم"), diameter_mm: 18.0, currency: "QAR", country: "Qatar", value: "1DH" },
            Coin { name: "5 Dirhams", native_name: Some("٥ درهم"), diameter_mm: 20.0, currency: "QAR", country: "Qatar", value: "5DH" },
            Coin { name: "10 Dirhams", native_name: Some("١٠ درهم"), diameter_mm: 22.0, currency: "QAR", country: "Qatar", value: "10DH" },
            Coin { name: "25 Dirhams", native_name: Some("٢٥ درهم"), diameter_mm: 24.0, currency: "QAR", country: "Qatar", value: "25DH" },
            Coin { name: "50 Dirhams", native_name: Some("٥٠ درهم"), diameter_mm: 26.0, currency: "QAR", country: "Qatar", value: "50DH" },
        ],
    },
    CoinCategory {
        label: "Bahrain (BHD)",
        native_label: Some("البحرين (BHD)"),
        coins: &[
            Coin { name: "5 Fils", native_name: Some("٥ فلس"), diameter_mm: 17.0, currency: "BHD", country: "Bahrain", value: "5f" },
            Coin { name: "10 Fils", native_name: Some("١٠ فلس"), diameter_mm: 19.0, currency: "BHD", country: "Bahrain", value: "10f" },
            Coin { name: "25 Fils", native_name: Some("٢٥ فلس"), diameter_mm: 20.0, currency: "BHD", country: "Bahrain", value: "25f" },
            Coin { name: "50 Fils", native_name: Some("٥٠ فلس"), diameter_mm: 22.0, currency: "BHD", country: "Bahrain", value: "50f" },
            Coin { name: "100 Fils", native_name: Some("١٠٠ فلس"), diameter_mm: 24.0, currency: "BHD", country: "Bahrain", value: "100f" },
        ],
    },
    CoinCategory {
        label: "Lebanon (LBP)",
        native_label: Some("لبنان (LBP)"),
        coins: &[
            Coin { name: "25 Pounds", native_name: Some("٢٥ ليرة"), diameter_mm: 18.0, currency: "LBP", country: "Lebanon", value: "L£25" },
            Coin { name: "50 Pounds", native_name: Some("٥٠ ليرة"), diameter_mm: 20.0, currency: "LBP", country: "Lebanon", value: "L£50" },
            Coin { name: "100 Pounds", native_name: Some("١٠٠ ليرة"), diameter_mm: 22.0, currency: "LBP", country: "Lebanon", value: "L£100" },
            Coin { name: "250 Pounds", native_name: Some("٢٥٠ ليرة"), diameter_mm: 24.0, currency: "LBP", country: "Lebanon", value: "L£250" },
            Coin { name: "500 Pounds", native_name: Some("٥٠٠ ليرة"), diameter_mm: 26.0, currency: "LBP", country: "Lebanon", value: "L£500" },
        ],
    },
    CoinCategory {
        label: "Syria (SYP)",
        native_label: Some("سوريا (SYP)"),
        coins: &[
            Coin { name: "1 Pound", native_name: Some("١ ليرة"), diameter_mm: 19.0, currency: "SYP", country: "Syria", value: "£S1" },
            Coin { name: "2 Pounds", native_name: Some("٢ ليرة"), diameter_mm: 21.0, currency: "SYP", country: "Syria", value: "£S2" },
            Coin { name: "5 Pounds", native_name: Some("٥ ليرة"), diameter_mm: 23.0, currency: "SYP", country: "Syria", value: "£S5" },
            Coin { name: "10 Pounds", native_name: Some("١٠ ليرة"), diameter_mm: 25.0, currency: "SYP", country: "Syria", value: "£S10" },
            Coin { name: "25 Pounds", native_name: Some("٢٥ ليرة"), diameter_mm: 27.0, currency: "SYP", country: "Syria", value: "£S25" },
        ],
    },
    CoinCategory {
        label: "Taiwan (TWD)",
        native_label: Some("台灣 (TWD)"),
        coins: &[
            Coin { name: "1 Dollar", native_name: Some("壹圓"), diameter_mm: 20.0, currency: "TWD", country: "Taiwan", value: "NT$1" },
            Coin { name: "5 Dollars", native_name: Some("伍圓"), diameter_mm: 22.0, currency: "TWD", country: "Taiwan", value: "NT$5" },
            Coin { name: "10 Dollars", native_name: Some("拾圓"), diameter_mm: 26.0, currency: "TWD", country: "Taiwan", value: "NT$10" },
            Coin { name: "20 Dollars", native_name: Some("貳拾圓"), diameter_mm: 27.0, currency: "TWD", country: "Taiwan", value: "NT$20" },
            Coin { name: "50 Dollars", native_name: Some("伍拾圓"), diameter_mm: 28.0, currency: "TWD", country: "Taiwan", value: "NT$50" },
        ],
    },
    CoinCategory {
        label: "Hong Kong (HKD)",
        native_label: Some("香港 (HKD)"),
        coins: &[
            Coin { name: "10 Cents", native_name: Some("一毫"), diameter_mm: 17.5, currency: "HKD", country: "Hong Kong", value: "HK$0.10" },
            Coin { name: "20 Cents", native_name: Some("貳毫"), diameter_mm: 19.4, currency: "HKD", country: "Hong Kong", value: "HK$0.20" },
            Coin { name: "50 Cents", native_name: Some("五毫"), diameter_mm: 20.5, currency: "HKD", country: "Hong Kong", value: "HK$0.50" },
            Coin { name: "1 Dollar", native_name: Some("壹圓"), diameter_mm: 25.5, currency: "HKD", country: "Hong Kong", value: "HK$1" },
            Coin { name: "2 Dollars", native_name: Some("貳圓"), diameter_mm: 23.3, currency: "HKD", country: "Hong Kong", value: "HK$2" },
            Coin { name: "5 Dollars", native_name: Some("伍圓"), diameter_mm: 24.5, currency: "HKD", country: "Hong Kong", value: "HK$5" },
            Coin { name: "10 Dollars", native_name: Some("拾圓"), diameter_mm: 26.5, currency: "HKD", country: "Hong Kong", value: "HK$10" },
        ],
    },
    CoinCategory {
        label: "Macau (MOP)",
        native_label: Some("澳門 (MOP)"),
        coins: &[
            Coin { name: "10 Avos", native_name: None, diameter_mm: 18.0, currency: "MOP", country: "Macau", value: "10A" },
            Coin { name: "50 Avos", native_name: None, diameter_mm: 20.5, currency: "MOP", country: "Macau", value: "50A" },
            Coin { name: "1 Pataca", native_name: None, diameter_mm: 24.5, currency: "MOP", country: "Macau", value: "1P" },
            Coin { name: "5 Patacas", native_name: None, diameter_mm: 27.0, currency: "MOP", country: "Macau", value: "5P" },
        ],
    },
    CoinCategory {
        label: "Brunei (BND)",
        native_label: None,
        coins: &[
            Coin { name: "1 Sen", native_name: None, diameter_mm: 17.78, currency: "BND", country: "Brunei", value: "1¢" },
            Coin { name: "5 Sen", native_name: None, diameter_mm: 19.41, currency: "BND", country: "Brunei", value: "5¢" },
            Coin { name: "10 Sen", native_name: None, diameter_mm: 23.60, currency: "BND", country: "Brunei", value: "10¢" },
            Coin { name: "20 Sen", native_name: None, diameter_mm: 28.52, currency: "BND", country: "Brunei", value: "20¢" },
            Coin { name: "50 Sen", native_name: None, diameter_mm: 31.51, currency: "BND", country: "Brunei", value: "50¢" },
        ],
    },
    CoinCategory {
        label: "Maldives (MVR)",
        native_label: Some("ދިވެހިރާއްޖެ (MVR)"),
        coins: &[
            Coin { name: "1 Laari", native_name: None, diameter_mm: 16.0, currency: "MVR", country: "Maldives", value: "1L" },
            Coin { name: "5 Laari", native_name: None, diameter_mm: 17.5, currency: "MVR", country: "Maldives", value: "5L" },
            Coin { name: "10 Laari", native_name: None, diameter_mm: 19.0, currency: "MVR", country: "Maldives", value: "10L" },
            Coin { name: "25 Laari", native_name: None, diameter_mm: 21.0, currency: "MVR", country: "Maldives", value: "25L" },
            Coin { name: "50 Laari", native_name: None, diameter_mm: 23.0, currency: "MVR", country: "Maldives", value: "50L" },
            Coin { name: "1 Rufiyaa", native_name: None, diameter_mm: 25.0, currency: "MVR", country: "Maldives", value: "Rf1" },
            Coin { name: "2 Rufiyaa", native_name: None, diameter_mm: 27.0, currency: "MVR", country: "Maldives", value: "Rf2" },
        ],
    },
    CoinCategory {
        label: "Bhutan (BTN)",
        native_label: Some("འབྲུག (BTN)"),
        coins: &[
            Coin { name: "20 Chhertum", native_name: None, diameter_mm: 19.0, currency: "BTN", country: "Bhutan", value: "Ch20" },
            Coin { name: "25 Chhertum", native_name: None, diameter_mm: 20.0, currency: "BTN", country: "Bhutan", value: "Ch25" },
            Coin { name: "50 Chhertum", native_name: None, diameter_mm: 22.0, currency: "BTN", country: "Bhutan", value: "Ch50" },
            Coin { name: "1 Ngultrum", native_name: None, diameter_mm: 25.0, currency: "BTN", country: "Bhutan", value: "Nu1" },
        ],
    },
    CoinCategory {
        label: "Timor-Leste (USD)",
        native_label: Some("Timor-Leste (USD)"),
        coins: &[
            Coin { name: "1 Cent", native_name: None, diameter_mm: 17.0, currency: "USD", country: "Timor-Leste", value: "1¢" },
            Coin { name: "5 Cents", native_name: None, diameter_mm: 19.0, currency: "USD", country: "Timor-Leste", value: "5¢" },
            Coin { name: "10 Cents", native_name: None, diameter_mm: 21.0, currency: "USD", country: "Timor-Leste", value: "10¢" },
            Coin { name: "25 Cents", native_name: None, diameter_mm: 24.26, currency: "USD", country: "Timor-Leste", value: "25¢" },
            Coin { name: "50 Cents", native_name: None, diameter_mm: 27.0, currency: "USD", country: "Timor-Leste", value: "50¢" },
        ],
    },
    CoinCategory {
        label: "Serbia (RSD)",
        native_label: Some("Србија (RSD)"),
        coins: &[
            Coin { name: "1 Dinar", native_name: Some("1 динар"), diameter_mm: 18.0, currency: "RSD", country: "Serbia", value: "1дин" },
            Coin { name: "2 Dinara", native_name: Some("2 динара"), diameter_mm: 20.0, currency: "RSD", country: "Serbia", value: "2дин" },
            Coin { name: "5 Dinara", native_name: Some("5 динара"), diameter_mm: 22.0, currency: "RSD", country: "Serbia", value: "5дин" },
            Coin { name: "10 Dinara", native_name: Some("10 динара"), diameter_mm: 23.5, currency: "RSD", country: "Serbia", value: "10дин" },
            Coin { name: "20 Dinara", native_name: Some("20 динара"), diameter_mm: 25.5, currency: "RSD", country: "Serbia", value: "20дин" },
        ],
    },
    CoinCategory {
        label: "Bosnia (BAM)",
        native_label: Some("Bosna (BAM)"),
        coins: &[
            Coin { name: "5 Feninga", native_name: None, diameter_mm: 17.5, currency: "BAM", country: "Bosnia", value: "5f" },
            Coin { name: "10 Feninga", native_name: None, diameter_mm: 19.25, currency: "BAM", country: "Bosnia", value: "10f" },
            Coin { name: "20 Feninga", native_name: None, diameter_mm: 20.5, currency: "BAM", country: "Bosnia", value: "20f" },
            Coin { name: "50 Feninga", native_name: None, diameter_mm: 22.0, currency: "BAM", country: "Bosnia", value: "50f" },
            Coin { name: "1 Marka", native_name: None, diameter_mm: 24.0, currency: "BAM", country: "Bosnia", value: "1KM" },
            Coin { name: "2 Marke", native_name: None, diameter_mm: 26.0, currency: "BAM", country: "Bosnia", value: "2KM" },
        ],
    },
    CoinCategory {
        label: "Albania (ALL)",
        native_label: Some("Shqipëria (ALL)"),
        coins: &[
            Coin { name: "1 Lek", native_name: None, diameter_mm: 16.0, currency: "ALL", country: "Albania", value: "1L" },
            Coin { name: "5 Lekë", native_name: None, diameter_mm: 18.5, currency: "ALL", country: "Albania", value: "5L" },
            Coin { name: "10 Lekë", native_name: None, diameter_mm: 20.5, currency: "ALL", country: "Albania", value: "10L" },
            Coin { name: "20 Lekë", native_name: None, diameter_mm: 23.25, currency: "ALL", country: "Albania", value: "20L" },
            Coin { name: "50 Lekë", native_name: None, diameter_mm: 24.5, currency: "ALL", country: "Albania", value: "50L" },
            Coin { name: "100 Lekë", native_name: None, diameter_mm: 26.5, currency: "ALL", country: "Albania", value: "100L" },
        ],
    },
    CoinCategory {
        label: "North Macedonia (MKD)",
        native_label: Some("Северна Македонија (MKD)"),
        coins: &[
            Coin { name: "1 Denar", native_name: Some("1 денар"), diameter_mm: 16.0, currency: "MKD", country: "North Macedonia", value: "1ден" },
            Coin { name: "2 Denari", native_name: Some("2 денари"), diameter_mm: 18.5, currency: "MKD", country: "North Macedonia", value: "2ден" },
            Coin { name: "5 Denari", native_name: Some("5 денари"), diameter_mm: 20.5, currency: "MKD", country: "North Macedonia", value: "5ден" },
            Coin { name: "10 Denari", native_name: Some("10 денари"), diameter_mm: 22.0, currency: "MKD", country: "North Macedonia", value: "10ден" },
        ],
    },
    CoinCategory {
        label: "Bulgaria (BGN)",
        native_label: Some("България (BGN)"),
        coins: &[
            Coin { name: "1 Stotinka", native_name: Some("1 стотинка"), diameter_mm: 16.0, currency: "BGN", country: "Bulgaria", value: "1ст" },
            Coin { name: "2 Stotinki", native_name: Some("2 стотинки"), diameter_mm: 18.0, currency: "BGN", country: "Bulgaria", value: "2ст" },
            Coin { name: "5 Stotinki", native_name: Some("5 стотинки"), diameter_mm: 19.5, currency: "BGN", country: "Bulgaria", value: "5ст" },
            Coin { name: "10 Stotinki", native_name: Some("10 стотинки"), diameter_mm: 21.0, currency: "BGN", country: "Bulgaria", value: "10ст" },
            Coin { name: "20 Stotinki", native_name: Some("20 стотинки"), diameter_mm: 22.5, currency: "BGN", country: "Bulgaria", value: "20ст" },
            Coin { name: "50 Stotinki", native_name: Some("50 стотинки"), diameter_mm: 24.0, currency: "BGN", country: "Bulgaria", value: "50ст" },
            Coin { name: "1 Lev", native_name: Some("1 лев"), diameter_mm: 23.0, currency: "BGN", country: "Bulgaria", value: "1лв" },
        ],
    },
    CoinCategory {
        label: "Moldova (MDL)",
        native_label: Some("Moldova (MDL)"),
        coins: &[
            Coin { name: "1 Ban", native_name: None, diameter_mm: 15.0, currency: "MDL", country: "Moldova", value: "1b" },
            Coin { name: "5 Bani", native_name: None, diameter_mm: 16.5, currency: "MDL", country: "Moldova", value: "5b" },
            Coin { name: "10 Bani", native_name: None, diameter_mm: 17.5, currency: "MDL", country: "Moldova", value: "10b" },
            Coin { name: "25 Bani", native_name: None, diameter_mm: 18.5, currency: "MDL", country: "Moldova", value: "25b" },
            Coin { name: "50 Bani", native_name: None, diameter_mm: 19.5, currency: "MDL", country: "Moldova", value: "50b" },
        ],
    },
    CoinCategory {
        label: "Belarus (BYN)",
        native_label: Some("Беларусь (BYN)"),
        coins: &[
            Coin { name: "1 Kapyeyka", native_name: Some("1 капейка"), diameter_mm: 15.0, currency: "BYN", country: "Belarus", value: "1к" },
            Coin { name: "2 Kapyeyki", native_name: Some("2 капейкі"), diameter_mm: 17.5, currency: "BYN", country: "Belarus", value: "2к" },
            Coin { name: "5 Kapyeyek", native_name: Some("5 капеек"), diameter_mm: 19.5, currency: "BYN", country: "Belarus", value: "5к" },
            Coin { name: "10 Kapyeyek", native_name: Some("10 капеек"), diameter_mm: 21.5, currency: "BYN", country: "Belarus", value: "10к" },
            Coin { name: "20 Kapyeyek", native_name: Some("20 капеек"), diameter_mm: 23.0, currency: "BYN", country: "Belarus", value: "20к" },
            Coin { name: "50 Kapyeyek", native_name: Some("50 капеек"), diameter_mm: 24.5, currency: "BYN", country: "Belarus", value: "50к" },
        ],
    },
    CoinCategory {
        label: "Trinidad & Tobago (TTD)",
        native_label: None,
        coins: &[
            Coin { name: "1 Cent", native_name: None, diameter_mm: 16.0, currency: "TTD", country: "Trinidad & Tobago", value: "1¢" },
            Coin { name: "5 Cents", native_name: None, diameter_mm: 18.0, currency: "TTD", country: "Trinidad & Tobago", value: "5¢" },
            Coin { name: "10 Cents", native_name: None, diameter_mm: 20.0, currency: "TTD", country: "Trinidad & Tobago", value: "10¢" },
            Coin { name: "25 Cents", native_name: None, diameter_mm: 21.0, currency: "TTD", country: "Trinidad & Tobago", value: "25¢" },
            Coin { name: "50 Cents", native_name: None, diameter_mm: 23.0, currency: "TTD", country: "Trinidad & Tobago", value: "50¢" },
            Coin { name: "1 Dollar", native_name: None, diameter_mm: 26.5, currency: "TTD", country: "Trinidad & Tobago", value: "$1" },
        ],
    },
    CoinCategory {
        label: "Barbados (BBD)",
        native_label: None,
        coins: &[
            Coin { name: "1 Cent", native_name: None, diameter_mm: 17.0, currency: "BBD", country: "Barbados", value: "1¢" },
            Coin { name: "5 Cents", native_name: None, diameter_mm: 19.0, currency: "BBD", country: "Barbados", value: "5¢" },
            Coin { name: "10 Cents", native_name: None, diameter_mm: 21.0, currency: "BBD", country: "Barbados", value: "10¢" },
            Coin { name: "25 Cents", native_name: None, diameter_mm: 24.0, currency: "BBD", country: "Barbados", value: "25¢" },
            Coin { name: "1 Dollar", native_name: None, diameter_mm: 26.5, currency: "BBD", country: "Barbados", value: "$1" },
        ],
    },
    CoinCategory {
        label: "Bahamas (BSD)",
        native_label: None,
        coins: &[
            Coin { name: "1 Cent", native_name: None, diameter_mm: 19.05, currency: "BSD", country: "Bahamas", value: "1¢" },
            Coin { name: "5 Cents", native_name: None, diameter_mm: 21.21, currency: "BSD", country: "Bahamas", value: "5¢" },
            Coin { name: "10 Cents", native_name: None, diameter_mm: 17.91, currency: "BSD", country: "Bahamas", value: "10¢" },
            Coin { name: "15 Cents", native_name: None, diameter_mm: 24.26, currency: "BSD", country: "Bahamas", value: "15¢" },
            Coin { name: "25 Cents", native_name: None, diameter_mm: 24.26, currency: "BSD", country: "Bahamas", value: "25¢" },
        ],
    },
    CoinCategory {
        label: "East Caribbean (XCD)",
        native_label: None,
        coins: &[
            Coin { name: "1 Cent", native_name: None, diameter_mm: 16.0, currency: "XCD", country: "East Caribbean", value: "1¢" },
            Coin { name: "2 Cents", native_name: None, diameter_mm: 17.5, currency: "XCD", country: "East Caribbean", value: "2¢" },
            Coin { name: "5 Cents", native_name: None, diameter_mm: 19.0, currency: "XCD", country: "East Caribbean", value: "5¢" },
            Coin { name: "10 Cents", native_name: None, diameter_mm: 23.6, currency: "XCD", country: "East Caribbean", value: "10¢" },
            Coin { name: "25 Cents", native_name: None, diameter_mm: 24.0, currency: "XCD", country: "East Caribbean", value: "25¢" },
            Coin { name: "1 Dollar", native_name: None, diameter_mm: 26.5, currency: "XCD", country: "East Caribbean", value: "$1" },
        ],
    },
    CoinCategory {
        label: "Cuba (CUP)",
        native_label: None,
        coins: &[
            Coin { name: "1 Centavo", native_name: None, diameter_mm: 17.5, currency: "CUP", country: "Cuba", value: "1¢" },
            Coin { name: "5 Centavos", native_name: None, diameter_mm: 20.0, currency: "CUP", country: "Cuba", value: "5¢" },
            Coin { name: "20 Centavos", native_name: None, diameter_mm: 22.0, currency: "CUP", country: "Cuba", value: "20¢" },
            Coin { name: "1 Peso", native_name: None, diameter_mm: 24.5, currency: "CUP", country: "Cuba", value: "$1" },
            Coin { name: "3 Pesos", native_name: None, diameter_mm: 26.5, currency: "CUP", country: "Cuba", value: "$3" },
        ],
    },
    CoinCategory {
        label: "Dominican Republic (DOP)",
        native_label: Some("República Dominicana (DOP)"),
        coins: &[
            Coin { name: "1 Peso", native_name: None, diameter_mm: 20.5, currency: "DOP", country: "Dominican Republic", value: "$1" },
            Coin { name: "5 Pesos", native_name: None, diameter_mm: 24.5, currency: "DOP", country: "Dominican Republic", value: "$5" },
            Coin { name: "10 Pesos", native_name: None, diameter_mm: 27.0, currency: "DOP", country: "Dominican Republic", value: "$10" },
            Coin { name: "25 Pesos", native_name: None, diameter_mm: 28.5, currency: "DOP", country: "Dominican Republic", value: "$25" },
        ],
    },
    CoinCategory {
        label: "Fiji (FJD)",
        native_label: None,
        coins: &[
            Coin { name: "5 Cents", native_name: None, diameter_mm: 19.0, currency: "FJD", country: "Fiji", value: "5¢" },
            Coin { name: "10 Cents", native_name: None, diameter_mm: 23.6, currency: "FJD", country: "Fiji", value: "10¢" },
            Coin { name: "20 Cents", native_name: None, diameter_mm: 28.5, currency: "FJD", country: "Fiji", value: "20¢" },
            Coin { name: "50 Cents", native_name: None, diameter_mm: 31.5, currency: "FJD", country: "Fiji", value: "50¢" },
            Coin { name: "1 Dollar", native_name: None, diameter_mm: 25.0, currency: "FJD", country: "Fiji", value: "$1" },
            Coin { name: "2 Dollars", native_name: None, diameter_mm: 30.0, currency: "FJD", country: "Fiji", value: "$2" },
        ],
    },
    CoinCategory {
        label: "Papua New Guinea (PGK)",
        native_label: None,
        coins: &[
            Coin { name: "5 Toea", native_name: None, diameter_mm: 19.5, currency: "PGK", country: "Papua New Guinea", value: "5t" },
            Coin { name: "10 Toea", native_name: None, diameter_mm: 23.6, currency: "PGK", country: "Papua New Guinea", value: "10t" },
            Coin { name: "20 Toea", native_name: None, diameter_mm: 28.5, currency: "PGK", country: "Papua New Guinea", value: "20t" },
            Coin { name: "50 Toea", native_name: None, diameter_mm: 31.5, currency: "PGK", country: "Papua New Guinea", value: "50t" },
            Coin { name: "1 Kina", native_name: None, diameter_mm: 25.0, currency: "PGK", country: "Papua New Guinea", value: "K1" },
        ],
    },
    CoinCategory {
        label: "Samoa (WST)",
        native_label: None,
        coins: &[
            Coin { name: "10 Sene", native_name: None, diameter_mm: 18.0, currency: "WST", country: "Samoa", value: "10s" },
            Coin { name: "20 Sene", native_name: None, diameter_mm: 21.0, currency: "WST", country: "Samoa", value: "20s" },
            Coin { name: "50 Sene", native_name: None, diameter_mm: 24.0, currency: "WST", country: "Samoa", value: "50s" },
            Coin { name: "1 Tala", native_name: None, diameter_mm: 28.0, currency: "WST", country: "Samoa", value: "T1" },
        ],
    },
    CoinCategory {
        label: "Tonga (TOP)",
        native_label: None,
        coins: &[
            Coin { name: "5 Seniti", native_name: None, diameter_mm: 17.65, currency: "TOP", country: "Tonga", value: "5s" },
            Coin { name: "10 Seniti", native_name: None, diameter_mm: 20.5, currency: "TOP", country: "Tonga", value: "10s" },
            Coin { name: "20 Seniti", native_name: None, diameter_mm: 23.6, currency: "TOP", country: "Tonga", value: "20s" },
            Coin { name: "50 Seniti", native_name: None, diameter_mm: 28.5, currency: "TOP", country: "Tonga", value: "50s" },
            Coin { name: "1 Paʻanga", native_name: None, diameter_mm: 32.0, currency: "TOP", country: "Tonga", value: "T$1" },
            Coin { name: "2 Paʻanga", native_name: None, diameter_mm: 35.0, currency: "TOP", country: "Tonga", value: "T$2" },
        ],
    },
    CoinCategory {
        label: "Vanuatu (VUV)",
        native_label: None,
        coins: &[
            Coin { name: "1 Vatu", native_name: None, diameter_mm: 18.0, currency: "VUV", country: "Vanuatu", value: "1Vt" },
            Coin { name: "2 Vatu", native_name: None, diameter_mm: 20.5, currency: "VUV", country: "Vanuatu", value: "2Vt" },
            Coin { name: "5 Vatu", native_name: None, diameter_mm: 23.5, currency: "VUV", country: "Vanuatu", value: "5Vt" },
            Coin { name: "10 Vatu", native_name: None, diameter_mm: 23.6, currency: "VUV", country: "Vanuatu", value: "10Vt" },
            Coin { name: "20 Vatu", native_name: None, diameter_mm: 28.5, currency: "VUV", country: "Vanuatu", value: "20Vt" },
            Coin { name: "50 Vatu", native_name: None, diameter_mm: 31.5, currency: "VUV", country: "Vanuatu", value: "50Vt" },
            Coin { name: "100 Vatu", native_name: None, diameter_mm: 32.0, currency: "VUV", country: "Vanuatu", value: "100Vt" },
        ],
    },
    CoinCategory {
        label: "Solomon Islands (SBD)",
        native_label: None,
        coins: &[
            Coin { name: "10 Cents", native_name: None, diameter_mm: 23.6, currency: "SBD", country: "Solomon Islands", value: "10¢" },
            Coin { name: "20 Cents", native_name: None, diameter_mm: 28.5, currency: "SBD", country: "Solomon Islands", value: "20¢" },
            Coin { name: "50 Cents", native_name: None, diameter_mm: 31.5, currency: "SBD", country: "Solomon Islands", value: "50¢" },
            Coin { name: "1 Dollar", native_name: None, diameter_mm: 25.0, currency: "SBD", country: "Solomon Islands", value: "$1" },
            Coin { name: "2 Dollars", native_name: None, diameter_mm: 26.0, currency: "SBD", country: "Solomon Islands", value: "$2" },
        ],
    },
    CoinCategory {
        label: "Guyana (GYD)",
        native_label: None,
        coins: &[
            Coin { name: "1 Dollar", native_name: None, diameter_mm: 18.0, currency: "GYD", country: "Guyana", value: "$1" },
            Coin { name: "5 Dollars", native_name: None, diameter_mm: 21.5, currency: "GYD", country: "Guyana", value: "$5" },
            Coin { name: "10 Dollars", native_name: None, diameter_mm: 24.5, currency: "GYD", country: "Guyana", value: "$10" },
        ],
    },
    CoinCategory {
        label: "Suriname (SRD)",
        native_label: None,
        coins: &[
            Coin { name: "1 Cent", native_name: None, diameter_mm: 14.0, currency: "SRD", country: "Suriname", value: "1¢" },
            Coin { name: "5 Cents", native_name: None, diameter_mm: 16.0, currency: "SRD", country: "Suriname", value: "5¢" },
            Coin { name: "10 Cents", native_name: None, diameter_mm: 18.0, currency: "SRD", country: "Suriname", value: "10¢" },
            Coin { name: "25 Cents", native_name: None, diameter_mm: 20.0, currency: "SRD", country: "Suriname", value: "25¢" },
            Coin { name: "1 Dollar", native_name: None, diameter_mm: 24.0, currency: "SRD", country: "Suriname", value: "$1" },
        ],
    },
    CoinCategory {
        label: "Libya (LYD)",
        native_label: Some("ليبيا (LYD)"),
        coins: &[
            Coin { name: "50 Dirhams", native_name: Some("٥٠ درهم"), diameter_mm: 19.0, currency: "LYD", country: "Libya", value: "50d" },
            Coin { name: "100 Dirhams", native_name: Some("١٠٠ درهم"), diameter_mm: 22.0, currency: "LYD", country: "Libya", value: "100d" },
        ],
    },
    CoinCategory {
        label: "Sudan (SDG)",
        native_label: Some("السودان (SDG)"),
        coins: &[
            Coin { name: "10 Qirsh", native_name: Some("١٠ قرش"), diameter_mm: 18.0, currency: "SDG", country: "Sudan", value: "10q" },
            Coin { name: "20 Qirsh", native_name: Some("٢٠ قرش"), diameter_mm: 20.0, currency: "SDG", country: "Sudan", value: "20q" },
            Coin { name: "50 Qirsh", native_name: Some("٥٠ قرش"), diameter_mm: 22.0, currency: "SDG", country: "Sudan", value: "50q" },
            Coin { name: "1 Pound", native_name: Some("١ جنيه"), diameter_mm: 25.0, currency: "SDG", country: "Sudan", value: "£1" },
        ],
    },
    CoinCategory {
        label: "Madagascar (MGA)",
        native_label: None,
        coins: &[
            Coin { name: "1 Ariary", native_name: None, diameter_mm: 15.5, currency: "MGA", country: "Madagascar", value: "Ar1" },
            Coin { name: "2 Ariary", native_name: None, diameter_mm: 17.0, currency: "MGA", country: "Madagascar", value: "Ar2" },
            Coin { name: "5 Ariary", native_name: None, diameter_mm: 18.5, currency: "MGA", country: "Madagascar", value: "Ar5" },
            Coin { name: "10 Ariary", native_name: None, diameter_mm: 20.0, currency: "MGA", country: "Madagascar", value: "Ar10" },
            Coin { name: "20 Ariary", native_name: None, diameter_mm: 22.0, currency: "MGA", country: "Madagascar", value: "Ar20" },
            Coin { name: "50 Ariary", native_name: None, diameter_mm: 24.0, currency: "MGA", country: "Madagascar", value: "Ar50" },
        ],
    },
    CoinCategory {
        label: "Namibia (NAD)",
        native_label: None,
        coins: &[
            Coin { name: "5 Cents", native_name: None, diameter_mm: 16.0, currency: "NAD", country: "Namibia", value: "5¢" },
            Coin { name: "10 Cents", native_name: None, diameter_mm: 19.0, currency: "NAD", country: "Namibia", value: "10¢" },
            Coin { name: "50 Cents", native_name: None, diameter_mm: 22.0, currency: "NAD", country: "Namibia", value: "50¢" },
            Coin { name: "1 Dollar", native_name: None, diameter_mm: 20.0, currency: "NAD", country: "Namibia", value: "$1" },
            Coin { name: "5 Dollars", native_name: None, diameter_mm: 23.0, currency: "NAD", country: "Namibia", value: "$5" },
            Coin { name: "10 Dollars", native_name: None, diameter_mm: 26.0, currency: "NAD", country: "Namibia", value: "$10" },
        ],
    },
    CoinCategory {
        label: "Angola (AOA)",
        native_label: None,
        coins: &[
            Coin { name: "50 Cêntimos", native_name: None, diameter_mm: 17.0, currency: "AOA", country: "Angola", value: "50¢" },
            Coin { name: "1 Kwanza", native_name: None, diameter_mm: 20.0, currency: "AOA", country: "Angola", value: "Kz1" },
            Coin { name: "2 Kwanzas", native_name: None, diameter_mm: 22.0, currency: "AOA", country: "Angola", value: "Kz2" },
            Coin { name: "5 Kwanzas", native_name: None, diameter_mm: 24.0, currency: "AOA", country: "Angola", value: "Kz5" },
            Coin { name: "10 Kwanzas", native_name: None, diameter_mm: 26.0, currency: "AOA", country: "Angola", value: "Kz10" },
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_the_typescript_source() {
        // `src/utils/coinReferences.ts` holds 658 coins; a drift here means the port is stale.
        assert_eq!(COIN_COUNT, 658);
        assert_eq!(all_coins().count(), COIN_COUNT);
    }

    #[test]
    fn lookup_and_search_behave_like_the_app() {
        let quarter = coin_by_name("Quarter").expect("Quarter");
        assert_eq!(quarter.diameter_mm, 24.26);
        assert_eq!(quarter.currency, "USD");
        assert!(coin_by_name("quarter").is_none(), "exact match only");
        assert!(!search_coins("  ").is_empty() == false);
        let japan = search_coins("japan");
        assert!(japan.iter().all(|c| c.country == "Japan"));
        let euro = search_coins("euro");
        assert!(euro.iter().any(|c| c.currency == "EUR"));
    }
}

/// Total coins in the table (658).
pub const COIN_COUNT: usize = 658;

pub fn all_coins() -> impl Iterator<Item = &'static Coin> {
    COIN_CATEGORIES.iter().flat_map(|c| c.coins.iter())
}

/// Exact-name lookup, matching the app's `getCoinByName`.
pub fn coin_by_name(name: &str) -> Option<&'static Coin> {
    all_coins().find(|c| c.name == name)
}

/// Case-insensitive search over name, native name and country (the app's `searchCoins`).
pub fn search_coins(query: &str) -> Vec<&'static Coin> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    all_coins()
        .filter(|c| {
            c.name.to_lowercase().contains(&q)
                || c.native_name.is_some_and(|n| n.to_lowercase().contains(&q))
                || c.country.to_lowercase().contains(&q)
        })
        .collect()
}
