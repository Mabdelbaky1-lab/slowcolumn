<!--
Not published yet. The same content as README.md, written for readers in Arabic. REPEAT: as in README.md.
Three rules, because GitHub sets the direction of each paragraph by its first letter:
- every paragraph, title and list entry starts with an Arabic word
- every formula, code and command stands in <code dir="ltr">
- blocks of code stand outside of <div dir="rtl">
-->

<h1 align="center" dir="rtl"><img src="docs/pictures/sign.svg" width="32" height="32" alt=""> العمود البطيء</h1>

<p align="center" dir="rtl"><b>اعرف أي عمود يبطّئ ملف الإكسل، ولماذا، وماذا تكتب بدلًا منه.</b></p>

<p align="center" dir="rtl"><a href="https://mabdelbaky1-lab.github.io/slowcolumn/ar/"><b>افتح «العمود البطيء»</b></a>. لا يحتاج إلى تثبيت، ولا يُرفع ملفك إلى أي مكان.</p>

<p align="center"><a href="README.md">English</a> · العربية</p>

<!-- REPEAT 1: as in README.md -->
<p align="center"><a href="https://mabdelbaky1-lab.github.io/slowcolumn/ar/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/pictures/answer-ar-dark.png"><img src="docs/pictures/answer-ar-light.png" width="820" alt="نتيجة ملف المثال: قد تجعلك المعادلات تنتظر على جهاز بطيء، والأرجح أن الأبطأ هو العمود B في ورقة التقرير. وتحتها الملف مرسوم كورقة، يأخذ فيها العمود B نسبة 59 بالمئة من العرض، والعمود C نسبة 27 بالمئة، وعمود في ورقة أخرى 13 بالمئة."></picture></a></p>

<div dir="rtl">

اسحب ملفك إلى الصفحة، أو اضغط «جرّب مثالًا» فيها. يقرأ متصفحك الملف داخل الصفحة نفسها. البرنامج مجاني، ويعمل على Windows وعلى أجهزة Mac وعلى الجوال.

## ماذا يقدّم لك

### العمود، والسبب، ومعادلة أخرى

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/pictures/change-ar-dark.png"><img src="docs/pictures/change-ar-light.png" width="780" alt="النصيحة الأولى في المثال، العمود B، 59 بالمئة: كل خلية تمر على القائمة كلها. السبب: 640 خلية فيها هذه المعادلة، وكل منها تقرأ 4 ملايين خلية. وتحته المعادلة الحالية، ثم درجة التأكد."></picture></p>

في المثال 640 صفًا في ورقة «التقرير»، يمر كل منها على أربعة أعمدة كاملة بكل صفوفها، وعددها 1,048,576. ومجموع ذلك 2.7 مليار خلية، وكلها تقريبًا فارغة. أما المعادلة الأخرى فتتوقف عند آخر صف مستخدم وتعطي النتائج نفسها.

لا يقول البرنامج إن النتيجة تبقى نفسها إلا بعد أن يفحص خلايا ملفك، ويعرض لك ما فحصه. وإذا لم يستطع التحقق من شيء، قال ذلك. وإذا لم يعرف معادلة تعطي النتيجة نفسها بالتأكيد، لم يقترح شيئًا. ولا يعرض أي نوع من المعادلات إلا بعد اختباره في برنامج إكسل نفسه ([ملفات هذا الاختبار](proof-workbooks)).

### «هذا الملف ليس السبب»

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/pictures/other-ar-dark.png"><img src="docs/pictures/other-ar-light.png" width="780" alt="هذا الملف ليس السبب. كل معادلاته معًا تحتاج إلى أقل من ثانية. وتحتها صورة لا عمود عريضًا فيها، ثم بداية ثلاثة اختبارات، دقيقة لكل منها."></picture></p>

قرأنا 49 سؤالًا لأشخاص لديهم ملف بطيء. في نحو 4 من كل 10 منها لم يكن السبب في الملف، بل في بطاقة الرسومات أو الشبكة أو وظيفة إضافية أو تحديث لبرنامج Office. عندها يقول لك البرنامج ذلك، ويقودك عبر ثلاثة اختبارات، دقيقة لكل منها.

### وأيضًا

- **أي تغيير أبطأ الملف؟** اسحب النسخة القديمة والجديدة معًا، فتُرسمان بالمقياس نفسه.
- **ما الذي يجعل الملف كبيرًا؟** صور، أو صفوف فارغة ملوّنة، أو بيانات جدول محوري مخزنة مرتين: كم يأخذ كل جزء، وما الذي يمكن حذفه.
- **أي معادلات تقرأ من أي ورقة؟** انظر هنا قبل أن تحذف ورقة.
- **نتيجة يمكنك عرضها.** بطاقة فيها النسب والأوقات دون أسماء ملفك ومحتواه (لكن شكله يظهر فيها، مثل أحرف الأعمدة وعدد الأوراق)، وصفحة واحدة لمديرك، وسؤال جاهز لقسم تقنية المعلومات.
- **لغتان.** العربية والإنجليزية، وتُرسم ورقتك من اليمين إلى اليسار إذا كانت كذلك.

## ملفك يبقى على جهازك

لست مضطرًا إلى تصديقنا، تأكد بنفسك:

1. **افصل الإنترنت.** افتح الصفحة، ثم افصل الإنترنت، ثم افتح ملفك.
2. **راقب الشبكة.** اضغط <kbd>F12</kbd> واختر Network ثم افتح ملفك. لن يظهر أي طلب إلى أي موقع.
3. **اقرأ القاعدة.** هذه الصفحة تمنع نفسها من أي اتصال بالقاعدة <code dir="ltr">connect-src 'none'</code>، والمتصفح هو الذي يفرض هذا المنع. ولا توجد فيها أدوات تتبّع ولا ملفات تعريف ارتباط ولا أجزاء من مواقع أخرى.

كل ما نعد به، وما لا نعد به: [docs/PRIVACY.ar.md](docs/PRIVACY.ar.md).

## ما درجة التأكد؟

- **العمل يُحصى.** يقرأ البرنامج كل معادلة ويحصي الخلايا التي يجب أن تقرأها. وعندما يمكن أن يتوقف البحث مبكرًا، يعرف الحد الأدنى والحد الأقصى.
  <!-- REPEAT 2: when the prices are measured: **الوقت يُحسب.** قسنا في إكسل، على جهاز واحد، الوقت الذي تحتاجه كل دالة للخلية الواحدة، و[الجدول](docs/prices.md) منشور للجميع. والجهاز الأبطأ يحتاج إلى وقت أطول، وقد يبلغ أضعاف ذلك، ولذلك فالنسب أدق من الثواني. اضغط <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F9</kbd> في إكسل واكتب كم ثانية يحتاج، فتتوافق كل الأوقات مع جهازك. -->
- **الوقت تقديري.** مصدره قياسات نشرها آخرون، وقد يختلف كثيرًا على جهازك. و[الجدول](docs/prices.md) منشور للجميع. والنسب أدق من الثواني. اضغط <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F9</kbd> في إكسل واكتب كم ثانية يحتاج، فتتوافق كل الأوقات مع جهازك.
- **كل نتيجة تذكر درجة التأكد**: مؤكد، أو شبه مؤكد، أو غير مؤكد، مع السبب. ولا نقول عن عمود إنه السبب دون دليل.

لا يستطيع البرنامج أن يرى جهازك، ولا الوظائف الإضافية، ولا وحدات الماكرو، ولا البيانات القادمة من ملفات أخرى. ويقرأ ملفات <code dir="ltr">.xlsx</code> و<code dir="ltr">.xlsm</code>، ولا يقرأ <code dir="ltr">.xls</code> القديم ولا <code dir="ltr">.xlsb</code> ولا ملفًا محميًا بكلمة مرور.

لا تكتفِ بكلامنا، فإكسل على جهازك يستطيع التحقق من الأمرين:

<!-- REPEAT 5: only when both workbooks were opened in the real Excel and agree -->

- **هل تبقى النتيجة نفسها؟** افتح [same-result.xlsx](proof-workbooks/same-result.xlsx). فيه 88 زوجًا، في كل زوج معادلة بطيئة وأخرى أسرع، والخلية B1 في ورقة <bdi>Answers</bdi> تعدّ الأزواج التي لا يوافقنا فيها إكسل على جهازك.
- **هل هي أسرع؟** نزّل من [صفحة التدريب](https://mabdelbaky1-lab.github.io/slowcolumn/ar/practice/) ملفًا بطيئًا ونسخته المُصلحة، وافتحهما، واضغط <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>F9</kbd> في كل منهما، واستخدم ساعة إيقاف.

## هذه الصفحة أم وظيفة إضافية؟

| اختر وظيفة إضافية مثل [FastExcel](https://fastexcel.wordpress.com/) أو [MART](https://martforexcel.com/speed-up-excel-workbook) إذا | اختر «العمود البطيء» إذا |
|---|---|
| كان مسموحًا لك بالتثبيت، وتريد ثواني حقيقية مقيسة داخل إكسل على Windows | لم يكن مسموحًا لك بتثبيت شيء، أو كنت تعمل على جهاز Mac |
| كنت تحسّن المعادلات كل يوم | أردت أن تعرف **أي عمود** هو السبب، وهل تعطي معادلة أخرى **النتيجة نفسها مع خلايا ملفك** |
| | كان من الممكن ألا يكون السبب في الملف أصلًا |
| | أردت قراءة النتيجة بالعربية، أو عرضها على غيرك دون عرض الملف |

والجمع بينهما مفيد: اعرف العمود هنا، ثم قِسه هناك.

## في سطر الأوامر

<!-- REPEAT 3: after the test in Excel again. tests/readme.py says whether it still agrees with the program -->

اكتب اسم البرنامج ثم اسم الملف. وللنتيجة بالعربية أضف <code dir="ltr">--lang ar</code>.

</div>

```console
$ slowcolumn example.xlsx

On a slow computer, the formulas may make you wait. The slowest is most likely
column B on the sheet “Report”.
Calculating the whole file takes up to 8 minutes.

  Report!B         ███████████████▍            59%  up to 5 minutes
  Report!C         ███████▏                    27%  up to 2 minutes
  Items!B          ███▌                        13%  up to 1 minute
  the rest         ▎                            1%

1. Every cell goes through the whole list
   Report!B2:B641, Paid this quarter, about 59%, up to 5 minutes
   640 cells hold this formula, and each reads 4 million cells.
   ...
```

<div dir="rtl">

هل تُنشأ ملفاتك ببرنامج؟ أوقف الملف البطيء قبل إرساله:

</div>

```console
$ slowcolumn check example.xlsx --max-cells 1000000

example.xlsx is over the limit: its formulas read 10 million cells.
Allowed: 1 million cells.
On a slow computer, the formulas may make you wait. The slowest is most likely
column B on the sheet “Report”.
```

<div dir="rtl">

ينتهي الأمر بالرمز 0 إذا كان الملف ضمن الحد، و1 إذا تجاوزه، و2 إذا لم يُقرأ. ويعطي الخيار <code dir="ltr">--json</code> النتيجة كاملة للبرامج الأخرى، دون أسماء أو معادلات ما لم تطلبها.

نزّله لنظام Windows أو macOS أو Linux من [صفحة الإصدارات](https://github.com/Mabdelbaky1-lab/slowcolumn/releases/latest)، أو ابنِه بالأمر <code dir="ltr">cargo install --path crates/cli</code>. ونسخة Windows غير موقّعة رقميًا، ولذلك قد يسألك Windows قبل تشغيلها.

## تعلّم به

في صفحة [ملفات التدريب](https://mabdelbaky1-lab.github.io/slowcolumn/ar/practice/) اثنا عشر ملفًا، كل منها بطيء أو كبير أو سليم لسبب مختلف. خمّن أولًا، ثم اسحب الملف إلى الصفحة. وكل ما فيها من أشخاص وشركات وأرقام مختلَق.

## ابنِه بنفسك

المحرّك مكتوب بلغة Rust، وهو نفسه في الصفحة وفي سطر الأوامر. كيف يعمل: [docs/engine.md](docs/engine.md)، وكيف يمكنك المساعدة: [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md)، وفي أي متصفحات اختُبر: [docs/TESTED.md](docs/TESTED.md) (بالإنجليزية).

تحتاج إلى [Rust](https://rustup.rs) وإلى Node 26 وPython 3. ولا يُحمَّل أي برنامج إضافي، سوى أجزاء Rust الخاصة بالويب.

</div>

```sh
git clone https://github.com/Mabdelbaky1-lab/slowcolumn
cd slowcolumn
cargo test
node tools/build.mjs   # makes the folder "site", which works without a server
```

<div dir="rtl">

الصفحة على الإنترنت مصنوعة من هذا الكود، ويمكنك التأكد من ذلك: خذ الإصدار المكتوب في أسفل الصفحة، وابنِه، ثم قارن الملف <code dir="ltr">site/SHA256SUMS</code> عندك [بملف الصفحة](https://mabdelbaky1-lab.github.io/slowcolumn/SHA256SUMS). ويُبنى كل تعديل مرتين في مجلدين مختلفين، ويجب أن تتطابق النسختان تمامًا. وتستضيف GitHub الصفحة، ولذلك تعرف أن أحدًا فتحها، ككل جهة تستضيف موقعًا. لكنها لا ترى ملفك أبدًا.

## الرخصة

رخصة [MIT](LICENSE). ساعدت أدوات الذكاء الاصطناعي في العمل.

لا علاقة لهذا البرنامج بشركة Microsoft. وExcel علامة تجارية لها.

</div>
