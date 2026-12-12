# قلّاب Qallab

**يقلب الخطأ صح!** — fixes text typed in the wrong keyboard layout on Windows 10 and 11.

[العربية](#العربية) · [English](#english)

---

<div dir="rtl" lang="ar">

## العربية

كتبتَ «مرحبا» ولوحة المفاتيح على الإنجليزية فظهرت `lvpfh`؟ اضغط **Shift مرتين**، فيقلبها قلّاب ويبدّل اللغة. لا مسح ولا إعادة كتابة.

### الاستعمال

| تفعل | فيحدث |
|---|---|
| Shift مرتين | تحويل آخر كلمة وتبديل اللغة |
| Shift مرتين مرة أخرى فورًا | إرجاعها كما كانت |
| Ctrl مع Shift مرتين | تحويل النص المحدد |
| `=الاسم` ثم مسافة | كتابة نص الاختصار |
| Shift مرتين بعد الاختصار مباشرة | إرجاع ما كتبته |
| Ctrl + Shift + F12 | إيقاف مؤقت أو استئناف |

«Shift مرتين» أي ضغطتان على **المفتاح نفسه** خلال أقل من نصف ثانية دون مفتاح بينهما.

### التثبيت

نزّل من صفحة الإصدارات ملف `qallab-…-setup.exe` (أو النسخة المحمولة `zip`). الإصدارات الأولى **غير موقّعة** فسيحذّرك ويندوز؛ تأكد من الملف بمقارنة بصمته مع `SHA256SUMS`.

### الاختصارات والإعدادات

من قائمة أيقونة «ق» قرب الساعة: **تعديل الاختصارات** و**تعديل الإعدادات**. سطر لكل اختصار:

```
سلام = السلام عليكم ورحمة الله وبركاته
d, date = {date}
```

`{date}` تاريخ اليوم و`{time}` الساعة. واقتراحات جاهزة في [`suggestions/common.txt`](suggestions/common.txt).

### الأمانة أولًا

البرنامج يرى كل ما تكتب، فهو **أمانة**:

- **لا يتصل بأي شبكة.** لا يستورد أي مكتبة شبكية (يُفحص ذلك في كل بناء)، والمثبّت يضيف قاعدة في جدار الحماية تمنعه.
- **لا يحفظ ما تكتبه** في ملف ولا سجل.
- **لا يعمل في حقول كلمات المرور** التي يعرّف ويندوز بها.
- مفتوح المصدر برخصة MIT، صغير ليقرأه من شاء ويتحقق.

للتحقق بنفسك: `llvm-readobj --coff-imports qallab.exe` ولن تجد `ws2_32` ولا `winhttp` ولا `wininet`.

### حدود ينبغي أن تعرفها

- بعض البرامج لا تخبر أن الحقل سري، وكذلك كلمة المرور في نافذة الأوامر: **أوقف البرنامج مؤقتًا** هناك.
- لا يعمل داخل النوافذ المفتوحة بصلاحية المدير.
- النسخة المحمولة بلا قاعدة جدار حماية.
- تحويل التحديد قد ينسخه لحظة ثم يعيد الحافظة كما كانت؛ وإن كانت حافظة ويندوز السحابية مفعّلة فقد يزامن البرنامجُ الأصلي نسختَه.
- عند تحويل نص محدد من العربية إلى الإنجليزية تُقرأ «لا» مفتاح `b`، إذ لا يُعرف من النص وحده هل كانت `gh`. أما تحويل آخر كلمة فدقيق دائمًا.
- التصحيح التلقائي واقتراحات شريط العنوان قد تغيّر النص أثناء العمل.
- في Excel وما يشبهه لا يُحوَّل تحديدٌ من عدة أسطر. وفي جداول المتصفح (مثل Google Sheets) لا يستطيع قلّاب أن يعرفها، فلا تحوّل فيها تحديدًا من عدة أسطر.

</div>

---

## English

Typed `lvpfh` when you meant مرحبا? Tap **Shift twice**. Qallab rewrites the word and switches the layout.

| You do | Qallab does |
|---|---|
| Double Shift | Converts the last word and switches layout |
| Double Shift again, at once | Puts it back |
| Ctrl + double Shift | Converts the selected text |
| `=name` then Space | Types the shortcut's text |
| Double Shift right after a shortcut | Restores what you typed |
| Ctrl + Shift + F12 | Pauses or resumes |

"Double Shift" is two taps of the **same** Shift key within 400 ms with nothing in between.

### Install

Get `qallab-…-setup.exe` (or the portable zip) from the releases page. Early releases are
**unsigned**, so Windows will warn you; compare the file with `SHA256SUMS`.

### Shortcuts and settings

Both are plain text files in `%APPDATA%\qallab`, opened from the tray menu. Saved changes
apply at once. One shortcut per line, `name, alias = text`; `{date}` and `{time}` are filled
in. Names work in either layout. Ideas: [`suggestions/common.txt`](suggestions/common.txt).

### Trust

- **No network.** No networking library is imported (checked on every build), and the
  installer adds a firewall rule that blocks the program. Check it yourself with
  `llvm-readobj --coff-imports qallab.exe`: no `ws2_32`, `winhttp` or `wininet`.
- **Nothing typed is stored.** No files, no logs.
- **Password fields** that Windows reports are left alone.
- **Small and open** (MIT), so it can be read and built by anyone.

### Limits

- Some programs do not say a field is secret, and terminal password prompts cannot be
  detected: pause Qallab there.
- It does not work inside windows run as administrator.
- The portable version has no firewall rule.
- Converting a selection may copy it for a moment and then restore your clipboard. With
  Windows cloud clipboard on, the other program may sync its own copy. A program that
  takes more than a second to copy can leave the selection on your clipboard.
- Converting a selection from Arabic to English reads لا as the `b` key, since text alone
  cannot say whether it was `gh`. Fixing the last word is always exact.
- Autocorrect and address-bar suggestions can change text underneath it.
- In Excel, LibreOffice and WPS a selection of several lines is left alone, because a line
  break would leave the cell. Web spreadsheets such as Google Sheets cannot be told apart
  from other pages: do not convert a multi-line selection there.

### Build it yourself

```sh
cargo build --release      # on Windows 10 or 11, with Rust stable
```

See [CONTRIBUTING.md](CONTRIBUTING.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and
[SECURITY.md](SECURITY.md).

## Credits

MIT licence. Logic translated from [gswitch](https://github.com/arumata/gswitch),
© 2025 arumata.
