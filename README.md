<div align="center">

<p><a href="README.en.md"><img src="docs/media/lang-en.svg" alt="English" width="96"></a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo-for-dark.svg">
  <img src="docs/brand/logo-for-light.svg" alt="قلّاب Qallap" width="460">
</picture>

<h3 dir="rtl">قَلْبةٌ تُصحِّح، ووقتٌ يُربح!</h3>

<p dir="rtl">كتبتَ بلوحة المفاتيح الخاطئة؟ اضغط <b>Shift مرتين</b>.</p>
<p dir="rtl">مللت من كتابة بريدك الطويل كل مرة؟ أضف اختصارًا وانطلق.&nbsp;🚀</p>
<p dir="rtl">يحوّل الكلمة أو التحديد &nbsp;|&nbsp; اختصارات لعباراتك الطويلة &nbsp;|&nbsp; لصق آخر 20 منسوخًا &nbsp;|&nbsp; لا يتصل بالشبكة &nbsp;|&nbsp; مجاني ومفتوح المصدر</p>

<picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/demo-night.gif"><img src="docs/media/demo.gif" alt="رسم توضيحي: lvpfh تصير «مرحبا» بعد ضغط Shift مرتين" width="640"></picture>

<a href="https://github.com/ahmadramaddann/qallap/releases/download/v0.6.0/qallap-0.6.0-setup.exe"><img src="docs/media/download-windows-ar.svg" alt="تنزيل لويندوز (تجريبي)" width="250"></a>
<a href="https://github.com/ahmadramaddann/qallap/releases/download/v0.6.0/qallap-0.6.0-gnome.zip"><img src="docs/media/download-ubuntu-ar.svg" alt="تنزيل لأوبونتو (تجريبي)" width="250"></a>
<br>
<a href="https://github.com/ahmadramaddann/qallap/releases/download/v0.6.0/qallap-0.6.0-portable.zip"><img src="docs/media/download-portable-ar.svg" alt="النسخة المحمولة (تجريبي)" width="200"></a>

<p dir="rtl">ويندوز 10 و11 &nbsp;|&nbsp; أوبونتو 26.04 مع GNOME 50 (مرحلة أولى)</p>

[![Release](https://img.shields.io/github/v/release/ahmadramaddann/qallap?include_prereleases&color=2861EC)](https://github.com/ahmadramaddann/qallap/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-0AA595)](LICENSE)

</div>

<div dir="rtl" lang="ar">

## <picture><img src="docs/media/icons/install.svg" alt="" width="26" height="26"></picture>&nbsp;التثبيت

### على ويندوز

1. نزّل [`qallap-0.6.0-setup.exe`](https://github.com/ahmadramaddann/qallap/releases/download/v0.6.0/qallap-0.6.0-setup.exe) (أو [النسخة المحمولة](https://github.com/ahmadramaddann/qallap/releases/download/v0.6.0/qallap-0.6.0-portable.zip)).
2. شغّله. إن حذّرك ويندوز فلأن الملف **غير موقّع**.
3. تظهر نافذة قلّاب وحدها عند أول تشغيل.

للتأكد من سلامة الملف قبل تشغيله انظر [التحقق من الملف](docs/technical.md#التحقق-من-الملف-والشبكة).

### على أوبونتو (مرحلة أولى للتجربة)

فيها تحويل آخر كلمة والنص المحدد والاختصارات، وليس فيها بعدُ سجل اللصق ولا النافذة.

1. إن كنت تستعمل `gswitch` فأوقفه أولًا، فلا يعمل الاثنان معًا.
2. نزّل [`qallap-0.6.0-gnome.zip`](https://github.com/ahmadramaddann/qallap/releases/download/v0.6.0/qallap-0.6.0-gnome.zip) ثم ثبّته:<br>`gnome-extensions install --force qallap-0.6.0-gnome.zip`
3. سجّل الخروج ثم الدخول مرة واحدة.
4. فعّلها:<br>`gnome-extensions enable qallap@ahmadramaddann.github.io`

تحتاج أن تكون العربية والإنجليزية (الأمريكية أو البريطانية) مضافتين في إعدادات لوحة المفاتيح. وللإزالة وسائر التفاصيل انظر [أوبونتو بالتفصيل](docs/technical.md#أوبونتو-بالتفصيل).

## <picture><img src="docs/media/icons/usage.svg" alt="" width="26" height="26"></picture>&nbsp;أول استعمال

كتبتَ «مرحبا» ولوحة المفاتيح على الإنجليزية فظهرت `lvpfh`؟ اضغط **Shift مرتين**، فيقلبها قلّاب ويبدّل اللغة. لا مسح ولا إعادة كتابة.

| تفعل | فيحدث |
|---|---|
| Shift مرتين | تحويل آخر كلمة وتبديل اللغة |
| Shift مرتين مرة أخرى فورًا | إرجاعها كما كانت |
| Ctrl مع Shift مرتين | تحويل النص المحدد |

&rlm;«Shift مرتين» أي ضغطتان على **المفتاح نفسه** خلال أقل من نصف ثانية دون مفتاح بينهما.

&rlm;**تغيير المفاتيح (ويندوز):** من تبويب «المفاتيح» في النافذة تختار حركة الكلمة الأخيرة وحركة النص المحدد، كلًّا على حدة: Shift أو Ctrl مرتين، أو Ctrl+Shift، أو Alt+Shift، أو مفتاح F، أو تركيبة فيها Ctrl أو Alt. انتبه: Ctrl+Shift وAlt+Shift يبدّلان اللغة في كثير من الأجهزة، والتركيبة التي تختارها لا تصل إلى البرامج.

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/selection-night.gif"><img src="docs/media/selection.gif" alt="رسم توضيحي: تحديد نص كُتب بلوحة خاطئة ثم Ctrl مع Shift مرتين فيصير «السلام عليكم»" width="640"></picture></p>

## <picture><img src="docs/media/icons/shortcuts.svg" alt="" width="26" height="26"></picture>&nbsp;اختصاراتك

احفظ عباراتك الطويلة مرة واحدة، ثم اكتب `=الاختصار` واضغط مسافة، فيكتب قلّاب العبارة كاملة.

**ابدأ الاختصار دائمًا بعلامة =، فدونها لا يظهر شيء.** مثلًا `=سلام` ثم مسافة. ولإرجاع ما كتبت اضغط Shift مرتين فورًا.

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/shortcut-night.gif"><img src="docs/media/shortcut.gif" alt="رسم توضيحي: كتابة =سلام ثم مسافة فيكتب قلّاب العبارة كاملة" width="640"></picture></p>

- **على ويندوز:** أضف اختصاراتك وعدّلها واحذفها من النافذة، في تبويب **اختصاراتي**، وهو جدول «تكتب ← فيظهر». لا تكتب علامة `=` في خانة الاختصار. وإن وضعت في النص `{date}` أو `{time}` كُتب مكانها تاريخ اليوم أو الساعة.
- **على أوبونتو:** تُضاف في ملف نصي، وشرحه في [أوبونتو بالتفصيل](docs/technical.md#أوبونتو-بالتفصيل).

## <picture><img src="docs/media/icons/paste.svg" alt="" width="26" height="26"></picture>&nbsp;لصق ما نسخته سابقًا

هذه الميزة على ويندوز. أبقِ Ctrl وAlt مضغوطين واضغط V مرة بعد مرة حتى تصل إلى ما تريد، ثم ارفع يدك.

| تضغط | فيحدث |
|---|---|
| Ctrl&nbsp;+&nbsp;Alt&nbsp;+&nbsp;V | لصق أحدث ما نسخت؛ وكل ضغطة أخرى تستبدله بالأقدم منه |
| Ctrl&nbsp;+&nbsp;Alt&nbsp;+&nbsp;Shift&nbsp;+&nbsp;V | إضافة النسخة الأقدم التالية بعد الملصق |
| Ctrl&nbsp;+&nbsp;Alt&nbsp;+&nbsp;Shift&nbsp;+&nbsp;Enter | إضافتها في سطر جديد |
| Esc مع بقاء Ctrl وAlt | محو ما لصقته في هذه المرة |

يُحفظ آخر 20 نصًا **في الذاكرة فقط** ويزول بإغلاق البرنامج، ولا يُحفظ ما وسمه مدير كلمات المرور بأنه سري ولا ما نُسخ في حقل كلمة مرور. ويُمسح السجل من قائمة الأيقونة «مسح سجل اللصق».

برنامجا Word وExcel يستعملان Ctrl&nbsp;+&nbsp;Alt&nbsp;+&nbsp;V للّصق الخاص. وتغيير المفتاح أو إيقاف السجل في [الإعدادات](docs/technical.md#تعديل-الملفات-باليد-والإعدادات).

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/media/paste-night.gif"><img src="docs/media/paste.gif" alt="رسم توضيحي: Ctrl وAlt مع V مرة بعد مرة يلصق المنسوخات من الأحدث إلى الأقدم" width="640"></picture></p>

## <picture><img src="docs/media/icons/window.svg" alt="" width="26" height="26"></picture>&nbsp;النافذة والإيقاف المؤقت

انقر أيقونة قلّاب (الدائرة قرب الساعة) بالزر الأيسر:

- **اختصاراتي:** جدول اختصاراتك.
- **كيف أستعمله:** تبويب لكل ميزة فيه رسم متحرك وأسطر قليلة بالمفاتيح المعمول بها، ويظهر بعد التثبيت وبعد كل تحديث. وفيه زر يوقف اختصار «المفاتيح الثابتة» الذي يظهر عند ضغط Shift خمس مرات.
- **مربع التجربة** في أسفل الصفحتين، ولا يُحفظ ما يُكتب فيه.
- زر **English / العربية** يبدّل لغة النافذة والقوائم.

والنقر الأيمن على الأيقونة يفتح القائمة. وتُظهر الأيقونة **ق** حين تكتب بالعربية و**Q** حين تكتب بالإنجليزية.

**للإيقاف المؤقت أو الاستئناف** اضغط Ctrl&nbsp;+&nbsp;Shift&nbsp;+&nbsp;F12.

## <picture><img src="docs/media/icons/trust.svg" alt="" width="26" height="26"></picture>&nbsp;خصوصيتك

البرنامج يرى كل ما تكتب، فهو **أمانة**:

- **لا يتصل بأي شبكة**، والمثبّت يضيف قاعدة في جدار الحماية تمنعه.
- **لا يحفظ ما تكتبه ولا ما تنسخه** في ملف ولا سجل؛ سجل اللصق في الذاكرة فقط.
- **لا يعمل في حقول كلمات المرور** التي يعرّف ويندوز بها.
- مفتوح المصدر برخصة MIT، صغير ليقرأه من شاء ويتحقق.

## <picture><img src="docs/media/icons/limits.svg" alt="" width="26" height="26"></picture>&nbsp;قبل أن تستعمله: أهم الحدود

- بعض البرامج لا تخبر أن الحقل سري، وكذلك كلمة المرور في نافذة الأوامر: **أوقف البرنامج مؤقتًا** هناك.
- لا يعمل داخل النوافذ المفتوحة بصلاحية المدير.
- لا يعرف قلّاب كل نوافذ الأوامر؛ وفي التي لا يعرفها **يُنفَّذ كل سطر** من المنسوخ عند لصقه.
- مفاتيح اللصق تكتب حيث المؤشر، وخارج مربع النص قد تعمل الحروف عمل الاختصارات.

ثم اقرأ [الحدود الكاملة](docs/technical.md#الحدود-الكاملة).

## <picture><img src="docs/media/icons/thanks.svg" alt="" width="26" height="26"></picture>&nbsp;المساعدة وصفحات أخرى

- وجدت خللًا أو عندك اقتراح؟ [افتح بلاغًا](https://github.com/ahmadramaddann/qallap/issues). أو راسل qallap.app@gmail.com. وللثغرات الأمنية انظر [سياسة الأمان](SECURITY.md).
- [الصفحة التقنية](docs/technical.md): الإعدادات، والتحقق، وأوبونتو بالتفصيل، والحدود، والبناء من المصدر.
- [المساهمة](CONTRIBUTING.md) · [هوية قلّاب](docs/brand/README.md) · [English](README.en.md)
- رخصة MIT. والمنطق مترجم من [gswitch](https://github.com/arumata/gswitch)، © 2025 arumata.

</div>
