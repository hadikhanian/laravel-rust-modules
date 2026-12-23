# laravel-rust-modules

[![CI](https://github.com/hadikhanian/laravel-rust-modules/actions/workflows/ci.yml/badge.svg)](https://github.com/hadikhanian/laravel-rust-modules/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/laravel-rust-modules.svg)](https://crates.io/crates/laravel-rust-modules)
[![docs.rs](https://docs.rs/laravel-rust-modules/badge.svg)](https://docs.rs/laravel-rust-modules)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#مجوز)
[![MSRV](https://img.shields.io/badge/MSRV-1.99-blue.svg)](https://github.com/hadikhanian/laravel-rust-modules/blob/main/Cargo.toml)

[English](https://github.com/hadikhanian/laravel-rust-modules/blob/main/README.md)

> پکیج اجتماعی و غیررسمی. وابسته به Laravel یا پروژه Laravel Rust نیست و از طرف آن‌ها تایید نشده است.

کنترلر کوچک ماژول برای برنامه‌های [Laravel for Rust](https://laravel.com/rust).

در Rust ماژول یک crate کامپایل‌شده است، نه یک افزونه که هنگام اجرا بارگذاری شود. این پکیج تعیین می‌کند کدام providerهای ماژول‌های کامپایل‌شده هنگام بالا آمدن برنامه ثبت شوند، فهرست ماژول‌ها و پیش‌نیازهایشان را بررسی می‌کند، و دستورهایی برای مدیریت مجموعه فعال در اختیار می‌گذارد.

این پیاده‌سازی از ابتدا برای Rust نوشته شده و بر پایه چرخه `ServiceProvider` در Laravel for Rust کار می‌کند. ایده کلی فعال و غیرفعال کردن ماژول از [`nwidart/laravel-modules`](https://github.com/nwidart/laravel-modules) گرفته شده است؛ هیچ کدی از آن کپی یا ترجمه نشده و هیچ وابستگی یا تاییدی میان دو پروژه نیست.

## نصب

```bash
cargo add laravel-rust-modules
```

## توانایی‌ها

| توانایی | وضعیت | توضیح |
|---|---|---|
| فهرست صریح ماژول‌های کامپایل‌شده | پشتیبانی می‌شود | هر ماژول یک `ModuleDefinition` دارد |
| فعال‌سازی جدا برای هر استقرار | پشتیبانی می‌شود | `modules_statuses.json` |
| نبودن نام در فایل یعنی خاموش | پشتیبانی می‌شود | رفتار پیش‌فرض امن |
| جستجوی نام بدون حساسیت به بزرگی حرف | پشتیبانی می‌شود | نام اصلی از تعریف ماژول می‌آید |
| ثبت providerها به ترتیب اولویت | پشتیبانی می‌شود | اولویت کمتر زودتر ثبت می‌شود |
| پیش‌نیاز میان ماژول‌ها | پشتیبانی می‌شود | `.requires(&[...])` با بررسی نام ناشناس و چرخه |
| فعال‌سازی با در نظر گرفتن پیش‌نیاز | پشتیبانی می‌شود | روشن یا خاموش کردن در ترتیب نادرست رد می‌شود |
| رد نام تکراری | پشتیبانی می‌شود | نام تکراری برنامه را بالا نمی‌آورد |
| رد ماژول فعالی که کامپایل نشده | پشتیبانی می‌شود | خطا با نام ماژول |
| محافظت از فایل وضعیت خراب | پشتیبانی می‌شود | برنامه بالا نمی‌آید و فایل بازنویسی نمی‌شود |
| نوشتن امن فایل وضعیت | پشتیبانی می‌شود | نوشتن در فایل موقت و سپس جایگزینی |
| دستورهای ماژول | پشتیبانی می‌شود | `module:list`، `module:doctor`، `module:enable`، `module:disable`، `module:seed` |
| خروجی ماشین‌خوان | پشتیبانی می‌شود | `module:list --json` و `--only=enabled\|disabled` |
| بررسی فایل وضعیت بدون بالا آمدن برنامه | پشتیبانی می‌شود | `module:doctor [--path <file>] [--json]` |
| کنترلر در حافظه برای تست | پشتیبانی می‌شود | `ModuleController::for_testing` |
| اجرای seederها به ترتیب اولویت | پشتیبانی می‌شود | `module:seed [name]` |
| مسیرها، پیکربندی، رویدادها، کارها، زمان‌بندی، مهاجرت‌ها | از طریق `ServiceProvider` | کنترلر فقط ثبت provider را تعیین می‌کند؛ خود مشارکت‌ها همان پکیج معمول فریم‌ورک هستند |
| انتشار نام ماژول‌های فعال | پشتیبانی می‌شود | `ModuleController::enabled_names` |
| کشف ماژول از روی فایل‌های سیستم | پشتیبانی نمی‌شود | ماژول در Rust یک crate کامپایل‌شده است |
| بارگذاری کتابخانه در زمان اجرا | پشتیبانی نمی‌شود | مرز امنیتی و ABI، عمدا بسته است |
| نصب وابستگی در زمان اجرا | پشتیبانی نمی‌شود | وابستگی‌ها هنگام کامپایل حل می‌شوند |
| دستورهای ساخت ماژول و تولید فایل | پشتیبانی نمی‌شود | ماژول یک crate است: `cargo new` و بعد یک تعریف |
| ثبت نما، ترجمه و فایل عمومی | پشتیبانی نمی‌شود | در اختیار فریم‌ورک و provider خود ماژول است |
| ترتیب مهاجرت‌ها بر اساس اولویت | پشتیبانی نمی‌شود | `laravel-rust` مهاجرت‌ها را به ترتیب نام فایل اجرا می‌کند |
| فعال‌سازی بدون راه‌اندازی مجدد | پشتیبانی نمی‌شود | تغییر providerها از بالا آمدن بعدی اثر می‌کند |

## محدوده: چه چیزی به فریم‌ورک واگذار شده است

یک سیستم ماژول را می‌توان به دو شکل ساخت و همین انتخاب تعیین می‌کند پکیج چقدر هزینه نگهداری داشته باشد.

**شکل اول: خودش همه چیز را ثبت کند.** تعریف ماژول، مسیرها، نماها، ترجمه‌ها، فایل‌های عمومی، بخش پیکربندی و مهاجرت‌های آن ماژول را خودش ثبت می‌کند و پکیج دستورهایی دارد که این فایل‌ها را می‌سازد. روز اول راحت است: یک دستور یک برش آماده اجرا تولید می‌کند. هزینه‌اش این است که یک لایه ثبت دوم بین برنامه و فریم‌ورک قرار می‌گیرد و این لایه باید هر بار که API مسیر، نما، ترجمه، پیکربندی یا مهاجرت فریم‌ورک عوض می‌شود بازنویسی شود. روی فریم‌ورکی که هر هفته یک نسخه منتشر می‌کند، همین لایه تمام بودجه نگهداری پکیج را می‌خورد و هر نسخه جدید به یک بازبینی کامل تبدیل می‌شود.

**شکل دوم: ثبت خود فریم‌ورک را کنترل کند.** ماژول یک crate معمولی با یک `ServiceProvider` معمولی است. کنترلر تصمیم می‌گیرد کدام provider اجرا شود و هر چیزی که ماژول فراهم می‌کند با همان API مستند فریم‌ورک کار می‌کند. این پکیج عمدا شکل دوم است:

- هیچ بخشی از مسیریابی، جستجوی نما، ترجمه، پیکربندی یا مهاجرت اینجا دوباره پیاده نشده است؛
- تنها نوع‌هایی که از فریم‌ورک نام برده می‌شوند `Providers` و `ServiceProvider` هستند، پس نسخه‌ای که مسیر یا نما را تغییر دهد نمی‌تواند لایه ماژول را بشکند، چون لایه ماژول به آن‌ها دست نمی‌زند؛
- اینکه یک ماژول خاموش چه چیزی را از دست می‌دهد، خود فریم‌ورک تعریف می‌کند: provider آن اجرا نمی‌شود، پس مسیر، middleware، مهاجرت و دستورش وجود ندارد. مجموعه دوم قواعدی برای هم‌خوان نگه داشتن باقی نمی‌ماند؛
- به‌روزرسانی یعنی بالا بردن نسخه و اجرای تست‌ها، نه بازبینی یک لایه ثبت.

هزینه‌اش روشن است و بهتر است گفته شود: `module:make` وجود ندارد، فضای نام نما برای هر ماژول از این پکیج صادر نمی‌شود، بخش پیکربندی اختصاصی ماژول وجود ندارد، و خانواده `module:migrate` با توابع بازگشت هم نیست. ماژول این‌ها را با API خود فریم‌ورک می‌نویسد. در عوض کنترلر وعده‌اش را باریک و دقیق نگه می‌دارد: تعیین می‌کند کدام ماژول‌های کامپایل‌شده اجرا شوند، تصمیمی که نمی‌تواند کار کند را رد می‌کند، و می‌تواند پیش از هر استقرار تصمیم را بدون بالا آمدن برنامه توضیح دهد.

## سازگاری

| مورد | محدوده پشتیبانی | شاهد |
|---|---|---|
| `laravel-rust` | در `Cargo.toml` ببینید | با همان نسخه‌ای که در فایل است ساخته و تست شده |
| Rust | حداقل `1.99` | با `1.100.1` تست شده |
| سیستم عامل | Linux x86_64 | محیط بررسی فعلی |
| پایداری API | `0.4.x` | پیش از 1.0؛ نسخه‌گذاری معنایی و یادداشت انتشار |

نسخه فریم‌ورک عمدا اینجا تکرار نشده است. فایل `Cargo.toml` تنها مرجع است، پس هیچ انتشار این پکیج نمی‌تواند README را با بازه‌ای قدیمی جا بگذارد.

تصمیم معماری در [`docs/adr/0001-module-controller.md`](docs/adr/0001-module-controller.md) و تصمیم پیش‌نیازها، بررسی وضعیت و کنترلر حافظه‌ای در [`docs/adr/0002-module-requirements.md`](docs/adr/0002-module-requirements.md) آمده است.

## crateها

- [`laravel-rust-modules`](https://crates.io/crates/laravel-rust-modules) — اتصال به [`laravel-rust`](https://crates.io/crates/laravel-rust). [مستندات API](https://docs.rs/laravel-rust-modules).
- [`laravel-rust-modules-core`](https://crates.io/crates/laravel-rust-modules-core) — وضعیت، پیش‌نیازها و بررسی، مستقل از فریم‌ورک. [مستندات API](https://docs.rs/laravel-rust-modules-core).

## وابستگی‌های Cargo

وابستگی‌هایی که در `Cargo.toml` یک ماژول نوشته می‌شوند هنگام کامپایل برنامه حل می‌شوند. روشن یا خاموش کردن ماژول در زمان اجرا چیزی به فایل اجرایی اضافه یا از آن کم نمی‌کند.

برای کنار گذاشتن یک ماژول و وابستگی‌هایش از یک برنامه، آن crate را از وابستگی‌های آن برنامه یا از feature set حذف کنید.

## فایل وضعیت

```json
{
    "Catalog": true,
    "Billing": false
}
```

نبودن یک نام یعنی آن ماژول خاموش است. اگر ماژولی روشن باشد و کدش کامپایل نشده باشد، برنامه بالا نمی‌آید.

## استفاده

```rust
use laravel::Application;
use laravel_rust_modules::{
    ModuleController, ModuleDefinition, ModuleServiceProvider,
};

fn register_billing(providers: &mut laravel::foundation::Providers) {
    // providers.add(billing::ServiceProvider);
}

fn register_catalog(providers: &mut laravel::foundation::Providers) {
    // providers.add(catalog::ServiceProvider);
}

let modules = ModuleController::load(
    "modules_statuses.json",
    [
        ModuleDefinition::new("Billing", 10, register_billing),
        ModuleDefinition::new("Catalog", 20, register_catalog).requires(&["Billing"]),
    ],
)?;
let services = modules.clone();

Application::configure()
    .with_providers(move |providers| {
        modules.register_enabled(providers);
        providers.add(ModuleServiceProvider::new(services));
    })
    .create();
```

## پیش‌نیاز ماژول‌ها

هر ماژول می‌تواند ماژول‌هایی را اعلام کند که برای کار کردن باید کامپایل و روشن باشند:

```rust
ModuleDefinition::new("Checkout", 30, register_checkout)
    .requires(&["Billing", "Catalog"])
```

پیش‌نیازها همان لحظه بارگذاری کنترلر بررسی می‌شوند، پس یک گراف خراب هیچ‌وقت به یک درخواست نمی‌رسد:

- پیش‌نیازی که در برنامه کامپایل نشده، برنامه را با نام هر دو ماژول بالا نمی‌آورد؛
- چرخه در پیش‌نیازها برنامه را بالا نمی‌آورد و چرخه را نام می‌برد، مثل `Alpha -> Beta -> Alpha`؛
- ماژول روشنی که پیش‌نیازش خاموش است، برنامه را بالا نمی‌آورد.

فعال و غیرفعال کردن هم از همین گراف پیروی می‌کند. `module:enable` تا وقتی پیش‌نیاز خاموش است انجام نمی‌شود و `module:disable` تا وقتی ماژول روشن دیگری به آن نیاز دارد رد می‌شود. به ترتیب معکوس خاموش کنید: اول وابسته‌ها، بعد ماژولی که به آن نیاز دارند.

نام‌ها بدون حساسیت به بزرگی حرف مقایسه می‌شوند، ماژول نمی‌تواند پیش‌نیاز خودش باشد، و پیش‌نیاز الماسی چرخه نیست.

## دستورها

```text
module:list [--json] [--only=enabled|disabled]
module:doctor [--path <file>] [--json]
module:enable <name>
module:disable <name>
module:seed [name]
```

`module:list` برای هر ماژول کامپایل‌شده یک خط با اولویت، وضعیت و پیش‌نیازها چاپ می‌کند. `--json` همان فهرست را به شکل آرایه‌ای از اشیا با کلیدهای `name`، `priority`، `enabled` و `requires` چاپ می‌کند.

`module:seed` بدون نام، seeder همه ماژول‌های روشن را به ترتیب اولویت اجرا می‌کند. اجرای نام‌دار نیاز دارد آن ماژول روشن باشد.

## بررسی وضعیت

`module:doctor` فایل وضعیت را با فهرست کامپایل‌شده مقایسه می‌کند و همه مشکلات را گزارش می‌دهد، نه فقط اولی را. اگر خطایی پیدا شود با کد غیرصفر خارج می‌شود، پس می‌شود آن را به‌عنوان دروازه استقرار یا مرحله CI گذاشت.

```text
error   [requirement-disabled] `Catalog` is enabled but its requirement `Billing` is disabled
warning [stale-status-entry] `Retired` is listed as disabled but no such module is compiled; the entry can be removed
1 error(s), 1 warning(s) in `modules_statuses.json`.
```

با `--path` می‌توانید فایلی را بررسی کنید که جای دیگری ساخته شده است، مثل فایل وضعیت محیط مقصد پیش از استقرار، در برابر فهرستی که داخل فایل اجرایی کامپایل شده است. با `--json` خروجی شامل `path`، `ok`، `errors`، `warnings` و `findings` است.

همین بررسی به شکل تابع کتابخانه‌ای هم در دسترس است، پس می‌شود آن را از یک تست یا اسکریپت انتشار بدون بالا آمدن برنامه اجرا کرد:

```rust
let report = laravel_rust_modules::diagnose("modules_statuses.json", inventory);

if !report.is_ok() {
    for finding in report.findings() {
        eprintln!(
            "{} [{}] {}",
            finding.level().as_str(),
            finding.code(),
            finding.message()
        );
    }
}
```

کدهای گزارش ثابت‌اند: `status-file-missing`، `status-file-unreadable`، `status-file-invalid`، `invalid-module-name`، `duplicate-module-name`، `unknown-requirement`، `requirement-cycle`، `unknown-enabled-module`، `stale-status-entry` و `requirement-disabled`.

## تست

`ModuleController::for_testing` وضعیت را در حافظه نگه می‌دارد، پس تست به پوشه موقت نیاز ندارد و وضعیت بین اجراها نشت نمی‌کند:

```rust
let modules = ModuleController::for_testing(
    [
        ModuleDefinition::new("Billing", 10, register_billing),
        ModuleDefinition::new("Catalog", 20, register_catalog).requires(&["Billing"]),
    ],
    &["Billing"],
)?;
```

فقط ماژول‌های نام‌برده‌شده روشن شروع می‌کنند. پیش‌نیازها همچنان بررسی می‌شوند و `set_enabled` همچنان ترتیب ناممکن را رد می‌کند؛ فقط وضعیت از فرایند بیرون نمی‌رود.

## seederها

ماژول با `ModuleDefinition::with_seeder` یک seeder به خودش وصل می‌کند. seeder یک اشاره‌گر تابع است که یک future جعبه‌شده برمی‌گرداند. تراکنش و تکرارپذیری هر seeder در اختیار خودش است.

`module:seed` از کشف `db:seed` در `laravel-rust` جدا است. `priority` ترتیب `module:seed` را تعیین می‌کند، ولی seederهایی که با `with_seeders` فریم‌ورک ثبت شده‌اند را جابه‌جا نمی‌کند.

## مهاجرت‌ها

providerهای ماژول‌های روشن می‌توانند مهاجرت‌ها را با همان API معمول `laravel-rust` ثبت کنند. خاموش کردن یک provider جلوی ثبت مهاجرت‌هایش را می‌گیرد، ولی جدول‌های ساخته‌شده را پاک نمی‌کند.

`laravel-rust` همه مهاجرت‌های ثبت‌شده را به ترتیب نام فایل اجرا می‌کند. `priority` ماژول ترتیب ثبت provider را تعیین می‌کند، نه ترتیب مهاجرت را. اگر ترتیب بین ماژول‌ها مهم است نام فایل‌ها را قابل مرتب‌سازی بگذارید و نام‌ها را بین ماژول‌ها یکتا نگه دارید: دو ماژول با نام فایل مهاجرت یکسان یک اشکال خاموش در ترتیب هستند و هیچ دستوری اینجا آن را نمی‌بیند، چون یک ماژول کامپایل‌شده پوشه‌ای در زمان اجرا ندارد که خوانده شود.

## تغییر در زمان اجرا

`module:enable` و `module:disable` فایل وضعیت را به‌روز می‌کنند. برای تغییر providerها برنامه را دوباره راه‌اندازی کنید و پس از روشن کردن ماژولی که مهاجرت دارد، دستور مهاجرت معمول برنامه را اجرا کنید.

## پروژه

- [تصمیم معماری](docs/adr/0001-module-controller.md)
- [تصمیم پیش‌نیازها و بررسی](docs/adr/0002-module-requirements.md)
- [تغییرات](CHANGELOG.md)
- [مشارکت](CONTRIBUTING.md)
- [سیاست امنیتی](SECURITY.md)
- [فرایند انتشار](RELEASING.md)

## مجوز

تحت [Apache License, Version 2.0](LICENSE-APACHE) یا [MIT License](LICENSE-MIT)، به انتخاب شما.
