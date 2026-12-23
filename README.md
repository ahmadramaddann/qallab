# قلّاب Qallap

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
| Ctrl + Alt + V | لصق أحدث ما نسخت؛ وكل ضغطة أخرى تستبدله بالأقدم منه |
| Ctrl + Alt + Shift + V | إضافة النسخة الأقدم التالية بعد الملصق |
| Ctrl + Alt + Shift + Enter | إضافتها في سطر جديد |
| Esc مع بقاء Ctrl وAlt | محو ما لصقته في هذه المرة |

«Shift مرتين» أي ضغطتان على **المفتاح نفسه** خلال أقل من نصف ثانية دون مفتاح بينهما.

### لصق ما نسخته سابقًا

أبقِ Ctrl وAlt مضغوطين واضغط V مرة بعد مرة حتى تصل إلى ما تريد، ثم ارفع يدك. يُحفظ آخر 20 نصًا **في الذاكرة فقط** ويزول بإغلاق البرنامج، ولا يُحفظ ما وسمه مدير كلمات المرور بأنه سري ولا ما نُسخ في حقل كلمة مرور. يُمسح السجل من قائمة الأيقونة «مسح سجل اللصق»، ويُعطَّل بالإعداد `paste-history-size = 0`. برنامج Word وExcel يستعملان Ctrl + Alt + V للّصق الخاص: غيّر المفتاح بالإعداد `paste-cycle`.

### التثبيت

نزّل من صفحة الإصدارات ملف `qallap-…-setup.exe` (أو النسخة المحمولة `zip`). الإصدارات الأولى **غير موقّعة** فسيحذّرك ويندوز؛ تأكد من الملف بمقارنة بصمته مع `SHA256SUMS`.

### النافذة: اختصاراتك والتجربة

انقر أيقونة قلّاب (الدائرة قرب الساعة) بالزر الأيسر:

- **اختصاراتي:** جدول «تكتب ← فيظهر»، تضيف فيه وتعدّل وتحذف، ولا تكتب علامة `=` في خانة الاسم.
- **كيف أستعمله:** شرح قصير بالمفاتيح المعمول بها.
- **مربع التجربة** في أسفل الصفحتين، ولا يُحفظ ما يُكتب فيه.
- زر **English / العربية** يبدّل لغة النافذة والقوائم.

تظهر النافذة وحدها عند أول تشغيل. والنقر الأيمن على الأيقونة يفتح القائمة. وتُظهر الأيقونة **ق** حين تكتب بالعربية و**Q** حين تكتب بالإنجليزية.

### تعديل الملف باليد، والإعدادات

الاختصارات والإعدادات ملفان نصّيان في `%APPDATA%\qallap`، وتُفتح الإعدادات من القائمة «تعديل الإعدادات». سطر لكل اختصار:

```
سلام = السلام عليكم ورحمة الله وبركاته
d, date = {date}
```

`{date}` تاريخ اليوم و`{time}` الساعة. واقتراحات جاهزة في [`suggestions/common.txt`](suggestions/common.txt).

### الأمانة أولًا

البرنامج يرى كل ما تكتب، فهو **أمانة**:

- **لا يتصل بأي شبكة.** لا يستورد أي مكتبة شبكية (يُفحص ذلك في كل بناء)، والمثبّت يضيف قاعدة في جدار الحماية تمنعه.
- **لا يحفظ ما تكتبه ولا ما تنسخه** في ملف ولا سجل؛ سجل اللصق في الذاكرة فقط.
- **لا يعمل في حقول كلمات المرور** التي يعرّف ويندوز بها.
- مفتوح المصدر برخصة MIT، صغير ليقرأه من شاء ويتحقق.

للتحقق بنفسك: `llvm-readobj --coff-imports qallap.exe` ولن تجد `ws2_32` ولا `winhttp` ولا `wininet`.

### حدود ينبغي أن تعرفها

- بعض البرامج لا تخبر أن الحقل سري، وكذلك كلمة المرور في نافذة الأوامر: **أوقف البرنامج مؤقتًا** هناك.
- لا يعمل داخل النوافذ المفتوحة بصلاحية المدير.
- النسخة المحمولة بلا قاعدة جدار حماية.
- تحويل التحديد قد ينسخه لحظة ثم يعيد الحافظة كما كانت؛ وإن كانت حافظة ويندوز السحابية مفعّلة فقد يزامن البرنامجُ الأصلي نسختَه. وإن لم تصل النسخة خلال ثانية فلا يدخل سجلَّ اللصق ما يُنسخ في الثواني الثلاث التالية.
- عند تحويل نص محدد من العربية إلى الإنجليزية تُقرأ «لا» مفتاح `b`، إذ لا يُعرف من النص وحده هل كانت `gh`. أما تحويل آخر كلمة فدقيق دائمًا.
- التصحيح التلقائي واقتراحات شريط العنوان قد تغيّر النص أثناء العمل.
- لا يُحفظ للصق ما زاد على 5000 حرف، ولا تضع سلسلة لصق واحدة أكثر من 10000 حرف.
- ما فيه رمز تعبيري (إيموجي) أو مسافة جدولة (Tab) يُلصق ولا يُستبدل بضغطة تالية، لأن البرامج تختلف في محوه. وفي نوافذ الأوامر وجداول Excel يُتخطّى ما فيه أكثر من سطر. وتُحذف الأسطر الفارغة في آخر النسخة.
- لا يعرف قلّاب كل نوافذ الأوامر؛ وفي التي لا يعرفها **يُنفَّذ كل سطر** من المنسوخ عند انتقاله إلى ما بعده.
- مفاتيح اللصق تكتب حيث المؤشر، أكان مربع نص أم لا. وخارج مربع النص قد تعمل الحروف عمل الاختصارات، وضغطة V التالية ترسل مسحًا (Backspace).
- بعد اللصق مباشرة، لا يسري Ctrl أو Alt أو Shift الباقي مضغوطًا على النقر ولا على عجلة الفأرة: ارفع يدك ثم اضغط من جديد.
- في Excel وما يشبهه لا يُحوَّل تحديدٌ من عدة أسطر. وفي جداول المتصفح (مثل Google Sheets) لا يستطيع قلّاب أن يعرفها، فلا تحوّل فيها تحديدًا من عدة أسطر.

</div>

---

## English

Typed `lvpfh` when you meant مرحبا? Tap **Shift twice**. Qallap rewrites the word and switches the layout.

| You do | Qallap does |
|---|---|
| Double Shift | Converts the last word and switches layout |
| Double Shift again, at once | Puts it back |
| Ctrl + double Shift | Converts the selected text |
| `=name` then Space | Types the shortcut's text |
| Double Shift right after a shortcut | Restores what you typed |
| Ctrl + Shift + F12 | Pauses or resumes |
| Ctrl + Alt + V | Pastes the newest copy; each further press swaps it for an older one |
| Ctrl + Alt + Shift + V | Adds the next older copy after it |
| Ctrl + Alt + Shift + Enter | Adds it on a new line |
| Esc, with Ctrl + Alt still held | Removes what this round pasted |

"Double Shift" is two taps of the **same** Shift key within 400 ms with nothing in between.

### Paste recent copies

Keep Ctrl and Alt held and press V until you reach the one you want, then let go. The last
20 pieces of text are kept **in memory only** and are gone when Qallap closes. Copies that a
password manager marks as secret, and copies made in a password field, are not kept. Clear
the history from the tray menu, or turn it off with `paste-history-size = 0`. Word and Excel
use Ctrl + Alt + V for Paste Special: change the key with `paste-cycle`.

### Install

Get `qallap-…-setup.exe` (or the portable zip) from the releases page. Early releases are
**unsigned**, so Windows will warn you; compare the file with `SHA256SUMS`.

### The window: your shortcuts and a box to try

Left click the Qallap icon (the circle near the clock):

- **Shortcuts:** a table of what you type and what you get; add, change and delete there.
  You never type the `=` in the name box.
- **How to use:** a few lines naming the keys that are in use.
- A **try box** at the bottom of both pages; nothing typed in it is saved.
- The **العربية / English** button switches the language of the window and menus.

The window opens by itself on the first start. Right click the icon for the menu. The icon
shows **ق** while you type Arabic and **Q** while you type English.

### Editing the files by hand

Shortcuts and settings are plain text files in `%APPDATA%\qallap`; the settings open from
"Edit settings" in the menu. Saved changes apply by themselves. One shortcut per line,
`name, alias = text`; `{date}` and `{time}` are filled in. Names work in either layout.
Ideas: [`suggestions/common.txt`](suggestions/common.txt).

### Trust

- **No network.** No networking library is imported (checked on every build), and the
  installer adds a firewall rule that blocks the program. Check it yourself with
  `llvm-readobj --coff-imports qallap.exe`: no `ws2_32`, `winhttp` or `wininet`.
- **Nothing typed or copied is stored.** No files, no logs; the paste history is in memory.
- **Password fields** that Windows reports are left alone.
- **Small and open** (MIT), so it can be read and built by anyone.

### Limits

- Some programs do not say a field is secret, and terminal password prompts cannot be
  detected: pause Qallap there.
- It does not work inside windows run as administrator.
- The portable version has no firewall rule.
- Converting a selection may copy it for a moment and then restore your clipboard. With
  Windows cloud clipboard on, the other program may sync its own copy. A program that
  takes more than a second to copy can leave the selection on your clipboard. When no copy
  comes back within that second, nothing copied in the next 3 seconds enters the paste
  history.
- Converting a selection from Arabic to English reads لا as the `b` key, since text alone
  cannot say whether it was `gh`. Fixing the last word is always exact.
- Autocorrect and address-bar suggestions can change text underneath it.
- Copies over 5,000 characters are not kept, and one round of pasting puts at most 10,000
  characters on screen.
- A copy with an emoji or a tab is pasted but not swapped out by the next press, because
  programs differ in how they delete it. Terminals and spreadsheets skip copies of several
  lines. Line breaks at the end of a copy are dropped.
- Qallap does not recognise every terminal. In one it misses, each line break in a pasted
  copy runs what is before it.
- The paste keys type wherever the keyboard is, text box or not. Outside one, the letters
  may act as shortcuts, and pressing V again sends Backspaces.
- Right after a paste, Ctrl, Alt or Shift still held down do not apply to a click or the
  mouse wheel. Let go and press again.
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
