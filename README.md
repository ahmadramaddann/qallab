<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo-for-dark.svg">
  <img src="docs/brand/logo-for-light.svg" alt="قلّاب Qallap" width="460">
</picture>

<h3 dir="rtl">يقلب الخطأ صح ويجعل البطيء سريع!</h3>

<p dir="rtl">كتبتَ بلوحة المفاتيح الخاطئة؟ اضغط <b>Shift مرتين</b>.</p>
<p dir="rtl">مللت من كتابة بريدك الطويل كل مرة؟ أضف اختصارًا وانطلق.&nbsp;🚀</p>
<p dir="rtl">يحوّل الكلمة أو التحديد &nbsp;|&nbsp; اختصارات لعباراتك الطويلة &nbsp;|&nbsp; لصق آخر 20 منسوخًا &nbsp;|&nbsp; لا يتصل بالشبكة &nbsp;|&nbsp; مجاني ومفتوح المصدر</p>
<p>Typed in the wrong keyboard layout, Arabic or English? Tap <b>Shift twice</b>.</p>

<a href="https://github.com/ahmadramaddann/qallap/releases/download/v0.3.1/qallap-0.3.1-setup.exe"><img src="docs/media/download-windows.svg" alt="تنزيل لويندوز (تجريبي) · Download for Windows (beta)" width="250"></a>
<a href="https://github.com/ahmadramaddann/qallap/releases/download/v0.3.1/qallap-0.3.1-gnome.zip"><img src="docs/media/download-ubuntu.svg" alt="تنزيل لأوبونتو (تجريبي) · Download for Ubuntu (beta)" width="250"></a>
<br>
<a href="https://github.com/ahmadramaddann/qallap/releases/download/v0.3.1/qallap-0.3.1-portable.zip"><img src="docs/media/download-portable.svg" alt="النسخة المحمولة (تجريبي) · Portable for Windows (beta)" width="180"></a>

<p>Windows 10 · 11 &nbsp;|&nbsp; Ubuntu 26.04, GNOME 50 (first stage) &nbsp;|&nbsp; <a href="https://github.com/ahmadramaddann/qallap/releases/download/v0.3.1/SHA256SUMS">SHA256SUMS</a></p>

[![CI](https://github.com/ahmadramaddann/qallap/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ahmadramaddann/qallap/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ahmadramaddann/qallap?include_prereleases&color=2861EC)](https://github.com/ahmadramaddann/qallap/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-0AA595)](LICENSE)

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/demo-night.gif"><img src="docs/media/demo.gif" alt="رسم توضيحي: lvpfh تصير «مرحبا» بعد ضغط Shift مرتين" width="640"></picture>

<p><a href="#العربية">العربية</a> · <a href="#english">English</a></p>

</div>

---

<div dir="rtl" lang="ar">

## العربية

كتبتَ «مرحبا» ولوحة المفاتيح على الإنجليزية فظهرت `lvpfh`؟ اضغط **Shift مرتين**، فيقلبها قلّاب ويبدّل اللغة. لا مسح ولا إعادة كتابة.

### <picture><img src="docs/media/icons/usage.svg" alt="" width="26" height="26"></picture>&nbsp;الاستعمال

| تفعل | فيحدث |
|---|---|
| Shift مرتين | تحويل آخر كلمة وتبديل اللغة |
| Shift مرتين مرة أخرى فورًا | إرجاعها كما كانت |
| Ctrl مع Shift مرتين | تحويل النص المحدد |
| `=الاسم` ثم مسافة | كتابة نص الاختصار |
| Shift مرتين بعد الاختصار مباشرة | إرجاع ما كتبته |
| Ctrl&nbsp;+&nbsp;Shift&nbsp;+&nbsp;F12 | إيقاف مؤقت أو استئناف |
| Ctrl&nbsp;+&nbsp;Alt&nbsp;+&nbsp;V | لصق أحدث ما نسخت؛ وكل ضغطة أخرى تستبدله بالأقدم منه |
| Ctrl&nbsp;+&nbsp;Alt&nbsp;+&nbsp;Shift&nbsp;+&nbsp;V | إضافة النسخة الأقدم التالية بعد الملصق |
| Ctrl&nbsp;+&nbsp;Alt&nbsp;+&nbsp;Shift&nbsp;+&nbsp;Enter | إضافتها في سطر جديد |
| Esc مع بقاء Ctrl وAlt | محو ما لصقته في هذه المرة |

&rlm;«Shift مرتين» أي ضغطتان على **المفتاح نفسه** خلال أقل من نصف ثانية دون مفتاح بينهما.

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/selection-night.gif"><img src="docs/media/selection.gif" alt="رسم توضيحي: تحديد نص كُتب بلوحة خاطئة ثم Ctrl مع Shift مرتين فيصير «السلام عليكم»" width="640"></picture></p>

### <picture><img src="docs/media/icons/paste.svg" alt="" width="26" height="26"></picture>&nbsp;لصق ما نسخته سابقًا

أبقِ Ctrl وAlt مضغوطين واضغط V مرة بعد مرة حتى تصل إلى ما تريد، ثم ارفع يدك. يُحفظ آخر 20 نصًا **في الذاكرة فقط** ويزول بإغلاق البرنامج، ولا يُحفظ ما وسمه مدير كلمات المرور بأنه سري ولا ما نُسخ في حقل كلمة مرور. يُمسح السجل من قائمة الأيقونة «مسح سجل اللصق»، ويُعطَّل بالإعداد:<br>`paste-history-size = 0`<br>برنامج Word وExcel يستعملان Ctrl&nbsp;+&nbsp;Alt&nbsp;+&nbsp;V للّصق الخاص: غيّر المفتاح بالإعداد:<br>`paste-cycle`

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/paste-night.gif"><img src="docs/media/paste.gif" alt="رسم توضيحي: Ctrl وAlt مع V مرة بعد مرة يلصق المنسوخات من الأحدث إلى الأقدم" width="640"></picture></p>

### <picture><img src="docs/media/icons/install.svg" alt="" width="26" height="26"></picture>&nbsp;التثبيت على ويندوز

1. نزّل [`qallap-0.3.1-setup.exe`](https://github.com/ahmadramaddann/qallap/releases/download/v0.3.1/qallap-0.3.1-setup.exe) (أو [النسخة المحمولة](https://github.com/ahmadramaddann/qallap/releases/download/v0.3.1/qallap-0.3.1-portable.zip)).
2. تأكد من الملف بمقارنة بصمته مع [`SHA256SUMS`](https://github.com/ahmadramaddann/qallap/releases/download/v0.3.1/SHA256SUMS): في PowerShell اكتب:<br>`Get-FileHash qallap-0.3.1-setup.exe`
3. شغّله. إن حذّرك ويندوز فلأن الملف **غير موقّع**.

### <picture><img src="docs/media/icons/window.svg" alt="" width="26" height="26"></picture>&nbsp;النافذة: اختصاراتك والتجربة

انقر أيقونة قلّاب (الدائرة قرب الساعة) بالزر الأيسر:

- **اختصاراتي:** جدول «تكتب ← فيظهر»، تضيف فيه وتعدّل وتحذف، ولا تكتب علامة `=` في خانة الاسم.
- **كيف أستعمله:** تبويب لكل ميزة فيه رسم متحرك وأسطر قليلة بالمفاتيح المعمول بها، ويظهر بعد التثبيت وبعد كل تحديث. وفيه زر يوقف اختصار «المفاتيح الثابتة» الذي يظهر عند ضغط Shift خمس مرات.
- **مربع التجربة** في أسفل الصفحتين، ولا يُحفظ ما يُكتب فيه.
- زر **English / العربية** يبدّل لغة النافذة والقوائم.

تظهر النافذة وحدها عند أول تشغيل. والنقر الأيمن على الأيقونة يفتح القائمة. وتُظهر الأيقونة **ق** حين تكتب بالعربية و**Q** حين تكتب بالإنجليزية.

### <picture><img src="docs/media/icons/settings.svg" alt="" width="26" height="26"></picture>&nbsp;تعديل الملف باليد، والإعدادات

الاختصارات والإعدادات ملفان نصّيان في <code dir="ltr">%APPDATA%\qallap</code>، وتُفتح الإعدادات من القائمة «تعديل الإعدادات». سطر لكل اختصار:

```
سلام = السلام عليكم ورحمة الله وبركاته
d, date = {date}
```

&rlm;`{date}` تاريخ اليوم و`{time}` الساعة. واقتراحات جاهزة في [`suggestions/common.txt`](suggestions/common.txt).

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/shortcut-night.gif"><img src="docs/media/shortcut.gif" alt="رسم توضيحي: كتابة =سلام ثم مسافة فيكتب قلّاب العبارة كاملة" width="640"></picture></p>

### <picture><img src="docs/media/icons/terminal.svg" alt="" width="26" height="26"></picture>&nbsp;على أوبونتو (مرحلة أولى للتجربة)

إضافة لسطح مكتب GNOME 50 على أوبونتو 26.04 (Wayland). فيها الآن: تحويل آخر كلمة بضغط Shift مرتين، وإرجاعها، وتحويل النص المحدد بـ Ctrl مع Shift مرتين، والإيقاف المؤقت من الأيقونة أو بـ Ctrl&nbsp;+&nbsp;Shift&nbsp;+&nbsp;F12. والاختصارات: `=الاسم` ثم مسافة. أما سجل اللصق والنافذة فلم تُضَف بعد.

1. إن كنت تستعمل `gswitch` فأوقفه أولًا، فلا يعمل الاثنان معًا.
2. نزّل [`qallap-0.3.1-gnome.zip`](https://github.com/ahmadramaddann/qallap/releases/download/v0.3.1/qallap-0.3.1-gnome.zip) ثم ثبّته:<br>`gnome-extensions install --force qallap-0.3.1-gnome.zip`
3. سجّل الخروج ثم الدخول مرة واحدة.
4. فعّلها:<br>`gnome-extensions enable qallap@ahmadramaddann.github.io`

**ابدأ الاختصار دائمًا بعلامة =، فدونها لا يظهر شيء.** مثلًا `=سلام` ثم مسافة. ولإرجاع ما كتبت اضغط Shift مرتين فورًا.

اختصاراتك في الملف `~/.config/qallap/shortcuts.txt`، سطر لكل اختصار بصيغة ملف ويندوز نفسها (`الاسم = النص`)، ويمكنك نسخ ملف `gswitch` إليه. تعمل التغييرات فورًا. وإن لم يوجد الملف عملت الأمثلة: `=سلام` و`=جزاك` و`=بسم` و`=d` و`=t`.

تحتاج أن تكون العربية والإنجليزية (الأمريكية أو البريطانية) مضافتين في إعدادات لوحة المفاتيح. ولإزالتها:

<div dir="ltr">

```
gnome-extensions uninstall qallap@ahmadramaddann.github.io
```

</div>

- لا تطلب صلاحية المدير، ولا تقرأ جهاز لوحة المفاتيح مباشرة، ولا تعمل على شاشة القفل.
- عند أي خطأ تتوقف وحدها وتبقى لوحة المفاتيح سليمة، وتبهت الأيقونة.
- بعض البرامج لا تخبر أن الحقل سري، وكذلك كلمة المرور في الطرفية: **أوقفها مؤقتًا** هناك.
- إن انتقلت إلى نافذة أو حقل آخر أثناء التحويل ضاعت الكلمة، ولا تُكتب في مكان آخر أبدًا.
- في الطرفية تبقى الكلمة التي فيها حركات (تشكيل) كما هي، ولا يُحوَّل فيها تحديد.
- **تحديد النص في Firefox** يكون بالفأرة أو بـ Shift مع الأسهم؛ أما Ctrl&nbsp;+&nbsp;A فلا يخبر Firefox النظامَ به. وإن حددت ثم ضغطت مفتاحًا آخر (كنسخ Ctrl&nbsp;+&nbsp;C) فحدد من جديد.
- مفتاح الإيقاف Ctrl&nbsp;+&nbsp;Shift&nbsp;+&nbsp;F12 يعمل والمؤشر في مكان كتابة؛ وفي غيره استعمل الأيقونة.
- لا تعمل في برامج X11 القديمة. ويتأخر الإصلاح في LibreOffice نحو نصف ثانية.
- الإضافة جزء من GNOME نفسه، فلا يمكن تخصيصها بقاعدة جدار حماية؛ وبدلًا من ذلك يفشل بناؤها إن استعملت الشبكة أو شغّلت برنامجًا آخر.

### <picture><img src="docs/media/icons/trust.svg" alt="" width="26" height="26"></picture>&nbsp;الأمانة أولًا

البرنامج يرى كل ما تكتب، فهو **أمانة**:

- **لا يتصل بأي شبكة.** لا يستورد أي مكتبة شبكية (يُفحص ذلك في كل بناء)، والمثبّت يضيف قاعدة في جدار الحماية تمنعه.
- **لا يحفظ ما تكتبه ولا ما تنسخه** في ملف ولا سجل؛ سجل اللصق في الذاكرة فقط.
- **لا يعمل في حقول كلمات المرور** التي يعرّف ويندوز بها.
- مفتوح المصدر برخصة MIT، صغير ليقرأه من شاء ويتحقق.

للتحقق بنفسك اكتب:

<div dir="ltr">

```
llvm-readobj --coff-imports qallap.exe
```

</div>

ولن تجد في الناتج `ws2_32` ولا `winhttp` ولا `wininet`.

### <picture><img src="docs/media/icons/limits.svg" alt="" width="26" height="26"></picture>&nbsp;حدود ينبغي أن تعرفها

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

### <picture><img src="docs/media/icons/paste.svg" alt="" width="26" height="26"></picture>&nbsp;Paste recent copies

Keep Ctrl and Alt held and press V until you reach the one you want, then let go. The last
20 pieces of text are kept **in memory only** and are gone when Qallap closes. Copies that a
password manager marks as secret, and copies made in a password field, are not kept. Clear
the history from the tray menu, or turn it off with `paste-history-size = 0`. Word and Excel
use Ctrl + Alt + V for Paste Special: change the key with `paste-cycle`.

### <picture><img src="docs/media/icons/install.svg" alt="" width="26" height="26"></picture>&nbsp;Install on Windows

1. Download [`qallap-0.3.1-setup.exe`](https://github.com/ahmadramaddann/qallap/releases/download/v0.3.1/qallap-0.3.1-setup.exe) (or the
   [portable zip](https://github.com/ahmadramaddann/qallap/releases/download/v0.3.1/qallap-0.3.1-portable.zip)).
2. Check it against [`SHA256SUMS`](https://github.com/ahmadramaddann/qallap/releases/download/v0.3.1/SHA256SUMS): in PowerShell,
   `Get-FileHash qallap-0.3.1-setup.exe`.
3. Run it. Windows warns because the file is **unsigned**.

### <picture><img src="docs/media/icons/window.svg" alt="" width="26" height="26"></picture>&nbsp;The window: your shortcuts and a box to try

Left click the Qallap icon (the circle near the clock):

- **Shortcuts:** a table of what you type and what you get; add, change and delete there.
  You never type the `=` in the name box.
- **How to use:** a tab for each feature with a small moving picture, naming the keys in
  use. It opens after installing and after an update, and has a button that turns off the
  Sticky Keys question Windows asks after five Shifts.
- A **try box** at the bottom of both pages; nothing typed in it is saved.
- The **العربية / English** button switches the language of the window and menus.

The window opens by itself on the first start. Right click the icon for the menu. The icon
shows **ق** while you type Arabic and **Q** while you type English.

### <picture><img src="docs/media/icons/settings.svg" alt="" width="26" height="26"></picture>&nbsp;Editing the files by hand

Shortcuts and settings are plain text files in `%APPDATA%\qallap`; the settings open from
"Edit settings" in the menu. Saved changes apply by themselves. One shortcut per line,
`name, alias = text`; `{date}` and `{time}` are filled in. Names work in either layout.
Ideas: [`suggestions/common.txt`](suggestions/common.txt).

### <picture><img src="docs/media/icons/terminal.svg" alt="" width="26" height="26"></picture>&nbsp;On Ubuntu (a first stage, to try)

An extension for GNOME 50 on Ubuntu 26.04 (Wayland). It fixes the last word with a double
Shift, puts it back, converts the selection with Ctrl + double Shift, and pauses from its
icon or with Ctrl + Shift + F12. Shortcuts work too: `=name`, then Space. Paste history
and the window are not in it yet.

1. If you use `gswitch`, stop it first: the two cannot work together.
2. Download [`qallap-0.3.1-gnome.zip`](https://github.com/ahmadramaddann/qallap/releases/download/v0.3.1/qallap-0.3.1-gnome.zip), then
   `gnome-extensions install --force qallap-0.3.1-gnome.zip`
3. Log out and in once.
4. `gnome-extensions enable qallap@ahmadramaddann.github.io`

**Start a shortcut with = every time: without it nothing appears.** For example `=d`,
then Space. A double Shift at once puts back what you typed.

Your shortcuts are in `~/.config/qallap/shortcuts.txt`, one `name = text` per line, as on
Windows; a `gswitch` shortcuts file can be copied there. Changes count at once. With no
file, the examples apply: `=سلام`, `=جزاك`, `=بسم`, `=d` and `=t`.

Arabic and English (US or UK) must both be in your keyboard settings. To remove it:
`gnome-extensions uninstall qallap@ahmadramaddann.github.io`

- It needs no administrator rights, does not read the keyboard device, and is off on the
  lock screen.
- On any error it stops by itself, leaves the keyboard working and dims its icon.
- Some programs do not say a field is secret, and terminal password prompts cannot be
  detected: pause it there.
- If you move to another window or field while a fix is being made, the word is lost. It
  is never typed somewhere else.
- In a terminal, a word typed with Arabic vowel marks is left as it is, and a selection
  is not converted.
- In Firefox, select with the mouse or Shift + arrows: it tells the system nothing of
  Ctrl + A. If you press another key after selecting (even Ctrl + C), select again.
- Ctrl + Shift + F12 works while the cursor is in a text field; elsewhere use the icon.
- It does not work in old X11 programs. In LibreOffice a fix takes about half a second.
- An extension is part of GNOME itself, so no firewall rule can be made for it alone.
  Instead, its build fails if it uses the network or starts another program.

### <picture><img src="docs/media/icons/trust.svg" alt="" width="26" height="26"></picture>&nbsp;Trust

- **No network.** No networking library is imported (checked on every build), and the
  installer adds a firewall rule that blocks the program. Check it yourself with
  `llvm-readobj --coff-imports qallap.exe`: no `ws2_32`, `winhttp` or `wininet`.
- **Nothing typed or copied is stored.** No files, no logs; the paste history is in memory.
- **Password fields** that Windows reports are left alone.
- **Small and open** (MIT), so it can be read and built by anyone.

### <picture><img src="docs/media/icons/limits.svg" alt="" width="26" height="26"></picture>&nbsp;Limits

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

### <picture><img src="docs/media/icons/terminal.svg" alt="" width="26" height="26"></picture>&nbsp;Build it yourself

```sh
cargo build --release      # on Windows 10 or 11, with Rust stable
linux/build.sh             # the GNOME extension; needs the wasm32-unknown-unknown target
```

See [CONTRIBUTING.md](CONTRIBUTING.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and
[SECURITY.md](SECURITY.md).

## <picture><img src="docs/media/icons/thanks.svg" alt="" width="26" height="26"></picture>&nbsp;Contributing and brand

Read [CONTRIBUTING.md](CONTRIBUTING.md). The icon, colours and type are fixed in
[docs/brand](docs/brand/README.md).

## <picture><img src="docs/media/icons/thanks.svg" alt="" width="26" height="26"></picture>&nbsp;Credits

MIT licence. Logic translated from [gswitch](https://github.com/arumata/gswitch),
© 2025 arumata.
