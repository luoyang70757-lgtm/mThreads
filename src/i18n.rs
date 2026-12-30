//! Lightweight UI translation table (Simplified Chinese / English).
//! Keeps all internal ids (`EntityType.id`, `Transform.id`, `Machine.name`) untouched;
//! translations are applied only at display time.

pub use crate::settings::Language;
use crate::settings::Theme;
use std::sync::atomic::{AtomicU8, Ordering};

static CURRENT: AtomicU8 = AtomicU8::new(1); // default ZhCn

pub fn set(lang: Language) {
    CURRENT.store(
        match lang {
            Language::En => 0,
            Language::ZhCn => 1,
        },
        Ordering::Relaxed,
    );
}

pub fn is_zh() -> bool {
    CURRENT.load(Ordering::Relaxed) == 1
}

pub fn theme_name(t: Theme) -> &'static str {
    if is_zh() {
        match t {
            Theme::Dark => "深色",
            Theme::Light => "浅色",
            Theme::Hacker => "极客",
        }
    } else {
        t.name()
    }
}

pub fn bookmark_name(en: &'static str) -> &'static str {
    if !is_zh() {
        return en;
    }
    match en {
        "Green" => "绿色",
        "Blue" => "蓝色",
        "Yellow" => "黄色",
        "Purple" => "紫色",
        "Red" => "红色",
        _ => en,
    }
}

/// Translate static UI labels; falls back to `en` if not mapped or in English mode.
pub fn t(en: &'static str) -> &'static str {
    if !is_zh() {
        #[cfg(target_os = "macos")]
        return match en {
            "New graph  (Ctrl+N)" => "New graph  (Cmd+N)",
            "Open…  (Ctrl+O)" => "Open…  (Cmd+O)",
            "Save  (Ctrl+S)" => "Save  (Cmd+S)",
            "Search graph… (Ctrl+F)" => "Search graph… (Cmd+F)",
            "New graph (Ctrl+N)" => "New graph (Cmd+N)",
            "Open a graph (Ctrl+O)" => "Open a graph (Cmd+O)",
            "Save (Ctrl+S)" => "Save (Cmd+S)",
            "Select all  (Ctrl+A)" => "Select all  (Cmd+A)",
            "Copy values  (Ctrl+C)" => "Copy values  (Cmd+C)",
            _ => en,
        };
        #[cfg(not(target_os = "macos"))]
        return en;
    }
    #[cfg(target_os = "macos")]
    match en {
        "New graph  (Ctrl+N)" => return "新建图谱  (Cmd+N)",
        "Open…  (Ctrl+O)" => return "打开…  (Cmd+O)",
        "Save  (Ctrl+S)" => return "保存  (Cmd+S)",
        "Search graph… (Ctrl+F)" => return "搜索图谱… (Cmd+F)",
        "New graph (Ctrl+N)" => return "新建图谱 (Cmd+N)",
        "Open a graph (Ctrl+O)" => return "打开图谱 (Cmd+O)",
        "Save (Ctrl+S)" => return "保存 (Cmd+S)",
        "Select all  (Ctrl+A)" => return "全选  (Cmd+A)",
        "Copy values  (Ctrl+C)" => return "复制值  (Cmd+C)",
        "Ctrl+N new · Ctrl+O open · Ctrl+S save · Ctrl+Z / Ctrl+Y undo/redo\nCtrl+A select all · Ctrl+C copy values · Ctrl+V paste text as entities\nCtrl+F search · Delete: delete selection" => {
            return "Cmd+N 新建 · Cmd+O 打开 · Cmd+S 保存 · Cmd+Z / Cmd+Y 撤销/重做\nCmd+A 全选 · Cmd+C 复制值 · Cmd+V 粘贴文本为实体\nCmd+F 搜索 · Delete 删除所选";
        }
        _ => {}
    }
    match en {
        // ---- Top menu & Ribbon tabs ----
        "File" => "文件",
        "New graph  (Ctrl+N)" => "新建图谱  (Ctrl+N)",
        "Open…  (Ctrl+O)" => "打开…  (Ctrl+O)",
        "Save  (Ctrl+S)" => "保存  (Ctrl+S)",
        "Save as…" => "另存为…",
        "Import" => "导入",
        "Export" => "导出",
        "Exit" => "退出",
        "Table: CSV / Excel (.csv .xlsx .xls)…" => "表格：CSV / Excel (.csv .xlsx .xls)…",
        "Maltego graph / bundle / GraphML / evidence zip…" => "Maltego 图谱 / 配置包 / GraphML / 证据压缩包…",
        "Text / paste (auto-detect entities)…" => "文本 / 粘贴（自动识别实体）…",
        "Graph files" => "图谱文件",
        "Reports" => "报告",
        "Images" => "图像",
        "Tables" => "表格",
        "Maltego graph (.mtgx)…" => "Maltego 图谱 (.mtgx)…",
        "Maltego graph (.mtgl)…" => "Maltego 图谱 (.mtgl)…",
        "GraphML (Gephi, yEd, Cytoscape)…" => "GraphML (Gephi、yEd、Cytoscape)…",
        "PDF report…" => "PDF 报告…",
        "HTML report…" => "HTML 报告…",
        "PNG image…" => "PNG 图像…",
        "JPEG image…" => "JPEG 图像…",
        "BMP image…" => "BMP 图像…",
        "SVG vector image…" => "SVG 矢量图…",
        "Excel workbook (.xlsx)…" => "Excel 工作簿 (.xlsx)…",
        "Entities (.csv)…" => "实体列表 (.csv)…",
        "Links (.csv)…" => "连接列表 (.csv)…",
        "Investigate" => "调查",
        "View" => "视图",
        "Layout" => "布局",
        "Transforms" => "转换",
        "Import | Export" => "导入 | 导出",
        "Settings" => "设置",
        "Search graph… (Ctrl+F)" => "搜索图谱… (Ctrl+F)",
        "Stop" => "停止",

        // ---- Ribbon groups & buttons ----
        "Graph" => "图谱",
        "New" => "新建",
        "New graph (Ctrl+N)" => "新建图谱 (Ctrl+N)",
        "Open" => "打开",
        "Open a graph (Ctrl+O)" => "打开图谱 (Ctrl+O)",
        "Save" => "保存",
        "Save (Ctrl+S)" => "保存 (Ctrl+S)",
        "Save as" => "另存为",
        "Entities" => "实体",
        "New entity" => "新建实体",
        "Add files" => "添加文件",
        "Add documents, images or videos from your computer.\nSelect a person (or any entity) first to link the files to it.\nYou can also drag files onto an entity." => "从本地添加文档、图片或视频。\n可先选中人物（或任意实体）以自动关联，也可直接拖放到实体上。",
        "Social media" => "社交媒体",
        "Link selected" => "连接所选",
        "Merge selected" => "合并所选",
        "New entity type…" => "新建实体类型…",
        "Edit" => "编辑",
        "Undo" => "撤销",
        "Redo" => "重做",
        "Copy values" => "复制值",
        "Delete" => "删除",
        "Selection" => "选择",
        "Select all" => "全选",
        "Select all  (Ctrl+A)" => "全选  (Ctrl+A)",
        "Invert selection" => "反选",
        "Same type" => "同类实体",
        "Select all of same type" => "选择所有同类实体",
        "Add parents" => "加入父节点",
        "Add children" => "加入子节点",
        "Add neighbours" => "加入相邻节点",
        "Select leaves" => "选择叶子节点",
        "Select leaves (no children)" => "选择叶子节点（无子节点）",
        "Bookmarked" => "已书签标记",
        "Select bookmarked" => "选择已书签标记的实体",
        "By type" => "按类型",
        "Path" => "路径",
        "Shortest path" => "最短路径",
        "Shortest path between 2 selected" => "所选两节点间的最短路径",
        "Select exactly 2 entities" => "请恰好选择 2 个实体",
        "Clear path" => "清除路径",
        "Clear path highlight" => "清除路径高亮",
        "Views" => "视图",
        "Entity list" => "实体列表",
        "Zoom" => "缩放",
        "Fit" => "适应画布",
        "Fit to screen" => "适应屏幕",
        "Fit the graph to the screen" => "将图谱缩放至适应屏幕",
        "Reset zoom" => "重置缩放",
        "Show" => "显示",
        "Entity labels" => "实体标签",
        "Link labels" => "连线标签",
        "Collections" => "聚合集合",
        "collection size" => "聚合阈值",
        "Re-collapse" => "重新折叠",
        "re-collapse" => "重新折叠",
        "Types" => "类型",
        "Show all" => "全部显示",
        "Entity size" => "实体大小",
        "Normal" => "默认",
        "By links" => "按连接数",
        "By weight" => "按权重",
        "Incoming" => "按入度",
        "Outgoing" => "按出度",
        "Appearance" => "外观",
        "Icons" => "图标",
        "Circles" => "圆形",
        "Language" => "语言",
        "Layout (selection if 3+ selected, else whole graph)" => "布局（选中 3 个及以上时仅作用于所选，否则作用于整张图）",
        "Organic" => "力导向",
        "Organic (force-directed)" => "力导向（有机布局）",
        "Clusters related entities naturally" => "自动聚拢关联实体",
        "Tree" => "树形",
        "Hierarchical (tree)" => "层级（树形）",
        "Top-down by link direction" => "按连接方向自上而下排列",
        "Circle" => "圆形",
        "Circular" => "圆形布局",
        "Entities on a circle, grouped by type" => "按类型分组排成圆环",
        "Block" => "分块",
        "Block (by type)" => "分块（按类型）",
        "Grids grouped by entity type" => "按实体类型分区排成网格",
        "Central" => "中心度",
        "Centrality" => "中心度布局",
        "Most-connected entities in the centre" => "连接最多的实体居中排列",
        "Options" => "选项",
        "Lock layout (entities stay put)" => "锁定布局（已有实体位置不动）",
        "Re-layout when transforms finish" => "转换完成后自动重新布局",
        "Run" => "运行",
        "Run transform" => "运行转换",
        "Run machine" => "运行任务链",
        "Manage" => "管理",
        "Transform manager" => "转换管理器",
        "Machines" => "任务链",
        "Manage machines" => "管理任务链",
        "Local scripts" => "本地脚本",
        "Local transforms: run your own programs" => "本地转换：运行自定义脚本/程序",
        "Jobs" => "任务",
        "Stop all" => "全部停止",
        "Table" => "表格",
        "CSV / Excel (.csv .xlsx .xls)" => "CSV / Excel (.csv .xlsx .xls)",
        "Graph file" => "图谱文件",
        "Maltego graph / bundle / GraphML / evidence zip" => "Maltego 图谱 / 配置包 / GraphML / 证据压缩包",
        "Text" => "文本",
        "Paste text and auto-detect entities" => "粘贴文本并自动识别实体",
        "Report" => "报告",
        "Image" => "图像",
        "Settings & keys" => "设置与密钥",
        "Entity types" => "实体类型",
        "Create your own entity types" => "创建自定义实体类型",
        "File types" => "文件关联",
        "Open .mthx / .madhu files with mThreads when double-clicked" => "双击 .mthx / .madhu 文件时用 mThreads 打开（目前仅支持 Linux/Windows）",
        "Help" => "帮助",
        "Shortcuts & about" => "快捷键与关于",

        // ---- Panels & tabs ----
        "Entity palette" => "实体面板",
        "Search types…" => "搜索类型…",
        "Drag onto the graph, or click +" => "拖放到画布中，或点击 + 添加",
        "Add to the centre of the graph" => "添加到画布中心",
        "Output" => "输出日志",
        "Clear" => "清空",
        "Copy" => "复制",
        "Details" => "详情",
        "Overview" => "概览",
        "Click a type to add it to the graph" => "点击一种类型即可添加到画布",
        "Select entities first" => "请先选择实体",
        "Run all applicable transforms" => "运行所有适用的转换",
        "> Run ALL applicable transforms" => "> 运行所有适用的转换",
        "Runs every keyless transform in every category" => "运行所有分类下无需 API 密钥的转换",
        "Run all in this category" => "运行此分类下全部转换",
        "> Run all in this category" => "> 运行此分类下全部转换",
        "Run all" => "全部运行",

        // ---- Context menu ----
        "Add entity here" => "在此处添加实体",
        "Add files here…" => "在此处添加文件…",
        "Documents, images or videos" => "文档、图片或视频",
        "Import text / paste entities…" => "导入文本 / 粘贴实体…",
        "Select" => "选择",
        "Applies to the selection if 3+ selected, else the whole graph" => "选中 3 个及以上时仅作用于所选，否则作用于整张图",
        "Attach files…" => "附加文件…",
        "Add documents, images or videos linked to the selection" => "添加文档、图片或视频并关联到所选实体",
        "Add social media…" => "添加社交媒体…",
        "LinkedIn, Instagram, Facebook, X, TikTok and more" => "支持 LinkedIn、Instagram、Facebook、X、TikTok 等",
        "Bookmark" => "书签",
        "None" => "无",
        "none" => "无",
        "Pin / unpin" => "固定 / 取消固定",
        "Link selected (first -> others)" => "连接所选（首个 -> 其余）",
        "Merge into first selected" => "合并到首个所选实体",
        "Find shortest path" => "查找最短路径",
        "Open in browser" => "在浏览器中打开",
        "Copy values  (Ctrl+C)" => "复制值  (Ctrl+C)",
        "Delete  (Del)" => "删除  (Del)",

        // ---- Details / Multi / Link ----
        "Nothing selected." => "未选中任何实体。",
        "• Click an entity to see and edit its properties.\n• Drag on empty space to box-select; Ctrl+click to add.\n• Shift+drag from one entity to another to draw a link.\n• Right-click for transforms, machines, bookmarks and more.\n• Right/middle-drag pans, scroll wheel zooms." => "• 点击实体查看和编辑属性。\n• 在空白处拖拽框选；Ctrl/Cmd+点击多选。\n• Shift+从一个实体拖到另一个实体可创建连线。\n• 右键打开转换、任务链、书签等菜单。\n• 右键/中键拖拽平移画布，滚轮缩放。",
        "Type" => "类型",
        "Value" => "值",
        "Weight" => "权重",
        "Pinned" => "固定",
        "fixed in layouts" => "布局时保持位置不动",
        "Created" => "创建时间",
        "Remove property" => "移除属性",
        "name" => "属性名",
        "value" => "属性值",
        "Add" => "添加",
        "Notes" => "备注",
        "Analyst notes…" => "分析备注…",
        "Open with the default app" => "使用默认应用打开",
        "Show in folder" => "在文件夹中显示",
        "Replace…" => "替换…",
        "Point this entity at another file" => "将此实体指向另一个文件",
        "File not found" => "找不到文件",
        "Locate file…" => "定位文件…",
        "Photo" => "照片",
        "Photo not found" => "找不到照片",
        "Choose photo…" => "选择照片…",
        "Remove photo" => "移除照片",
        "Open profile" => "打开主页",
        "Add documents, images or videos linked to this entity" => "添加文档、图片或视频并关联到此实体",
        "Attach file…" => "附加文件…",
        "Links" => "连接",
        "Copy value" => "复制值",
        "only these" => "仅保留此类",
        "Bookmark:" => "书签：",
        "Merge into first" => "合并到首个",
        "Link first -> others" => "首个 -> 其余连线",
        "Delete selected" => "删除所选",
        "Link" => "连接",
        "Label" => "标签",
        "Thickness" => "粗细",
        "Colour" => "颜色",
        "custom" => "自定义",
        "Style" => "样式",
        "dashed (manual link)" => "虚线（手动连接）",
        "Reverse direction" => "反转方向",
        "Delete link" => "删除连接",

        // ---- Social panel ----
        "Add a social media profile" => "添加社交媒体账号",
        "Tip: select a person first to link the profile to them." => "提示：先选中人物实体，即可自动将账号关联过去。",
        "Add profile" => "添加账号",
        "Open link" => "打开链接",
        "Check the profile in your browser" => "在浏览器中查看主页",

        // ---- Run / Overview / Investigate / List ----
        "Select one or more entities to see the transforms you can run on them." => "请选择一个或多个实体，以查看可运行的转换。",
        "filter transforms" => "筛选转换…",
        "Graph overview" => "图谱概览",
        "Count" => "数量",
        "Visible" => "显示",
        "select" => "选择",
        "Connection strength" => "关联紧密度",
        "Most connected entities" => "连接最密集的实体",
        "Select a single entity to rank everything by its connection to it." => "选中单个实体后，可按与其关联紧密度对其他实体排序。",
        "Entity" => "实体",
        "Hops" => "跳数",
        "Shared" => "共同邻居",
        "Filter" => "筛选",
        "In" => "入度",
        "Out" => "出度",
        "Props" => "属性数",

        // ---- Windows / dialogs ----
        "Password required" => "需要密码",
        "password" => "密码",
        "DNS-over-HTTPS resolver" => "DNS-over-HTTPS 解析器",
        "Max results per transform" => "单次转换最大结果数",
        "HTTP timeout (s)" => "HTTP 超时（秒）",
        "Parallel transform runs" => "并行转换数量",
        "API keys (optional)" => "API 密钥（可选）",
        "Keys are stored only in your local settings file. Transforms that need a key are marked '(needs key)'." => "密钥仅保存在本地设置文件中。需要密钥的转换会标记为“（需要密钥）”。",
        "Common subdomain wordlist" => "常见子域名字典",
        "Theme" => "主题",
        "Entity style" => "实体样式",
        "Re-layout (organic) when transforms finish" => "转换完成后自动重新布局（力导向）",
        "Lock layout: existing entities don't move on auto re-layout" => "锁定布局：自动重新布局时不移动已有实体",
        "Save settings" => "保存设置",
        "filter by name, category, input type or id" => "按名称、分类、输入类型或 id 筛选",
        "Transform" => "转换",
        "Category" => "分类",
        "Input types" => "输入类型",
        "Status" => "状态",
        "Id" => "ID",
        "any" => "任意",
        "key set" => "已配置密钥",
        "ready" => "就绪",
        "copy id (for machines)" => "复制 ID（用于任务链）",
        "Local transforms" => "本地转换",
        "Run your own programs or scripts as transforms (Python, PowerShell, bash, anything)." => "将本地程序或脚本（Python、PowerShell、Bash 等）作为转换运行。",
        "Arguments may use {value}, {type} and {props}. The entity is also passed in the env vars MTHREADS_VALUE, MTHREADS_TYPE, MTHREADS_PROPS.\nPrint one result per line:  Type|Value|Link label   or a JSON object {\"type\":..,\"value\":..,\"label\":..,\"props\":{..}}." => "参数支持占位符 {value}、{type}、{props}，同时通过环境变量 MTHREADS_VALUE、MTHREADS_TYPE、MTHREADS_PROPS 传递。\n每行输出一条结果：Type|Value|Link label，或 JSON 对象 {\"type\":..,\"value\":..,\"label\":..,\"props\":{..}}。",
        "Name" => "名称",
        "Command" => "命令",
        "Arguments" => "参数",
        "comma-separated type ids, or * for any" => "逗号分隔的类型 ID，或 * 表示任意类型",
        "Timeout (s)" => "超时（秒）",
        "Remove" => "移除",
        "Add local transform" => "添加本地转换",
        "Save & reload" => "保存并重载",
        "A machine runs steps in order. Each step lists transform ids (comma-separated); each transform runs on every entity found so far that it accepts. One step per line." => "任务链会按顺序执行每一步。每行表示一步，用逗号分隔多个转换 ID；每个转换会在当前已发现的所有适用实体上运行。",
        "Find transform ids in Transforms > Transform manager (click an id to copy it)." => "可在“转换 → 转换管理器”中查看转换 ID（点击即可复制）。",
        "Built-in" => "内置任务链",
        "copy to custom" => "复制到自定义",
        "Custom" => "自定义任务链",
        "Description" => "描述",
        "Steps (one per line):" => "步骤（每行一步）：",
        "New machine" => "新建任务链",
        "Save machines" => "保存任务链",
        "Custom entity types" => "自定义实体类型",
        "Add your own entity types (or override a built-in one by using its id). Local transforms can output them." => "添加自定义实体类型（使用已有 id 可覆盖内置类型），本地转换也可输出这些类型。",
        "id" => "ID",
        "category" => "分类",
        "icon text" => "图标简称",
        "Add type" => "添加类型",
        "About mThreads" => "关于 mThreads",
        "mThreads - OSINT link analysis" => "mThreads - 开源情报（OSINT）关联分析",
        "Mouse" => "鼠标操作",
        "Click: select · Ctrl/Shift+click: add to selection · Drag empty space: box select\nDrag entity: move · Shift+drag entity->entity: create link\nRight/middle drag: pan · Wheel: zoom · Right-click: context menu\nDouble-click collection: expand it" => "单击：选择 · Ctrl/Shift+单击：多选 · 空白处拖拽：框选\n拖拽实体：移动 · Shift+从实体拖到实体：创建连线\n右键/中键拖拽：平移 · 滚轮：缩放 · 右键点击：菜单\n双击聚合节点：展开",
        "Keyboard" => "键盘快捷键",
        "Ctrl+N new · Ctrl+O open · Ctrl+S save · Ctrl+Z / Ctrl+Y undo/redo\nCtrl+A select all · Ctrl+C copy values · Ctrl+V paste text as entities\nCtrl+F search · Delete: delete selection" => "Ctrl+N 新建 · Ctrl+O 打开 · Ctrl+S 保存 · Ctrl+Z / Ctrl+Y 撤销/重做\nCtrl+A 全选 · Ctrl+C 复制值 · Ctrl+V 粘贴文本为实体\nCtrl+F 搜索 · Delete 删除所选",
        "Public data sources: DNS-over-HTTPS (Google/Cloudflare/Quad9), crt.sh, rdap.org, RIPEstat, ipinfo.io, Shodan InternetDB & CVEDB, archive.org, Gravatar, GitHub, OpenStreetMap Nominatim, Wikipedia, DuckDuckGo, plus optional VirusTotal/Shodan keys. Respect each service's terms and rate limits, and only investigate targets you are authorised to." => "公开数据源：DNS-over-HTTPS（Google/Cloudflare/Quad9）、crt.sh、rdap.org、RIPEstat、ipinfo.io、Shodan InternetDB 与 CVEDB、archive.org、Gravatar、GitHub、OpenStreetMap Nominatim、Wikipedia、DuckDuckGo，以及可选的 VirusTotal/Shodan 密钥。请遵守各服务条款与速率限制，仅调查已获授权的目标。",
        "Import table" => "导入表格",
        "Choose an entity type for each column. Ignored columns become properties of the row's first entity." => "请为每一列选择实体类型。忽略的列会作为该行第一个实体的属性。",
        "(ignore -> property)" => "（忽略 -> 作为属性）",
        "Links between entities in the same row:" => "同一行实体间的连接方式：",
        "chain (col1 -> col2 -> col3 …)" => "链式（列1 -> 列2 -> 列3 …）",
        "star (first column -> every other column)" => "星形（第1列 -> 其他所有列）",
        "Import text" => "导入文本",
        "Paste any text: emails, domains, IPs, URLs, phones, hashes, CVEs, wallets… are detected automatically." => "粘贴任意文本：自动识别邮箱、域名、IP、URL、电话、哈希、CVE、加密钱包等。",
        "Treat every line as one entity of type:" => "将每一行作为以下类型的单个实体：",
        "Untitled" => "未命名",
        _ => en,
    }
}

pub fn etype_cat(cat: &str) -> &str {
    if !is_zh() {
        return cat;
    }
    match cat {
        "Infrastructure" => "基础设施",
        "Personal" => "个人与身份",
        "Groups & Places" => "组织与地点",
        "Security" => "安全情报",
        "Content & Misc" => "内容与杂项",
        "Custom" => "自定义",
        _ => cat,
    }
}

pub fn etype_name<'a>(id: &str, fallback: &'a str) -> &'a str {
    if !is_zh() {
        return fallback;
    }
    match id {
        "Domain" => "域名",
        "DNSName" => "DNS 名称",
        "MXRecord" => "MX 记录",
        "NSRecord" => "NS 记录",
        "IPv4" => "IPv4 地址",
        "IPv6" => "IPv6 地址",
        "Netblock" => "网段 (CIDR)",
        "AS" => "自治系统 (AS)",
        "URL" => "URL",
        "Website" => "网站",
        "Port" => "端口",
        "Technology" => "技术栈",
        "Person" => "人物",
        "Alias" => "别名 / 用户名",
        "EmailAddress" => "电子邮箱",
        "PhoneNumber" => "电话号码",
        "SocialProfile" => "社交账号",
        "Image" => "图片",
        "Video" => "视频",
        "Organization" => "组织机构",
        "Location" => "地点",
        "CVE" => "CVE 漏洞",
        "Hash" => "哈希值",
        "CryptoWallet" => "加密钱包",
        "Phrase" => "短语 / 文本",
        "Document" => "文档",
        "Hashtag" => "话题标签",
        _ => fallback,
    }
}

pub fn etype_desc<'a>(id: &str, fallback: &'a str) -> &'a str {
    if !is_zh() {
        return fallback;
    }
    match id {
        "Domain" => "已注册域名，例如 example.com",
        "DNSName" => "主机名或子域名，例如 www.example.com",
        "MXRecord" => "邮件交换服务器主机",
        "NSRecord" => "域名解析服务器主机",
        "IPv4" => "IPv4 地址",
        "IPv6" => "IPv6 地址",
        "Netblock" => "IP 网段 / CIDR",
        "AS" => "自治系统编号，例如 AS13335",
        "URL" => "完整 URL 地址",
        "Website" => "网站主机，例如 www.example.com",
        "Port" => "开放的网络端口",
        "Technology" => "软件 / 产品 / 框架",
        "Person" => "人物姓名",
        "Alias" => "网络昵称或用户名",
        "EmailAddress" => "电子邮箱地址",
        "PhoneNumber" => "电话号码",
        "SocialProfile" => "社交媒体平台主页链接",
        "Image" => "图片 URL 或本地图片文件",
        "Video" => "视频链接或本地视频文件",
        "Organization" => "公司或组织机构",
        "Location" => "地点、地址或经纬度",
        "CVE" => "漏洞编号",
        "Hash" => "文件哈希（MD5/SHA1/SHA256）",
        "CryptoWallet" => "加密货币钱包地址",
        "Phrase" => "自由文本 / 短语 / 记录",
        "Document" => "文档或文件",
        "Hashtag" => "话题标签",
        _ => fallback,
    }
}

pub fn tf_cat(cat: &str) -> &str {
    if !is_zh() {
        return cat;
    }
    match cat {
        "DNS" => "DNS",
        "Convert" => "格式转换",
        "Website" => "网站抓取",
        "Network & Routing" => "网络与路由",
        "WHOIS" => "WHOIS",
        "Threat Intel" => "威胁情报",
        "Identity & People" => "身份与人物",
        "Location" => "地理位置",
        "Search & Knowledge" => "搜索与知识",
        "Extract from Properties" => "从属性提取",
        "Local" => "本地脚本",
        _ => cat,
    }
}

pub fn tf_name<'a>(id: &str, fallback: &'a str) -> &'a str {
    if !is_zh() {
        return fallback;
    }
    match id {
        "dns.to_ip" => "查询 IP 地址 [DNS]",
        "dns.to_mx" => "查询 MX 记录 [DNS]",
        "dns.to_ns" => "查询 NS 记录 [DNS]",
        "dns.to_cname" => "查询 CNAME [DNS]",
        "dns.to_txt" => "查询 TXT 记录 [DNS]",
        "dns.to_spf" => "查询 SPF 发信方 [DNS]",
        "dns.to_dmarc" => "查询 DMARC 策略 [DNS]",
        "dns.to_soa" => "查询 SOA 记录 [DNS]",
        "dns.ptr" => "反向 DNS 查询主机名",
        "dns.common" => "枚举常见子域名 [字典]",
        "dns.crtsh" => "发现子域名 [证书透明度 crt.sh]",
        "conv.to_domain" => "提取主域名 [可注册域]",
        "conv.to_dnsname" => "提取 DNS 主机名",
        "conv.to_website" => "探测网站 [HTTPS/HTTP]",
        "conv.url_parts" => "解析 URL 组成 [属性]",
        "web.title" => "获取页面标题与服务器 [属性]",
        "web.headers" => "获取 HTTP 响应头 [属性]",
        "web.emails" => "提取页面邮箱",
        "web.phones" => "提取页面电话",
        "web.links" => "提取外链 URL",
        "web.domains" => "提取页面关联域名",
        "web.socials" => "提取页面社交账号",
        "web.tech" => "识别网站技术栈 [指纹]",
        "web.trackers" => "提取统计/广告追踪 ID",
        "web.robots" => "读取 robots.txt 与站点地图",
        "web.securitytxt" => "读取 security.txt 联系人",
        "web.wayback" => "查询历史 URL [Wayback Machine]",
        "net.netblock_rdap" => "查询网段与所有者 [RDAP]",
        "net.routing" => "查询网段与 AS [BGP 路由]",
        "net.as_info" => "查询 AS 所属机构",
        "net.as_prefixes" => "查询 AS 宣告网段",
        "net.netblock_ips" => "枚举网段内 IP",
        "net.ip_location" => "IP 地理定位 [ipinfo]",
        "net.ip_org" => "查询 IP 组织/AS/主机名 [ipinfo]",
        "net.internetdb" => "查询端口/CVE/主机名 [InternetDB]",
        "whois.domain" => "查询域名 WHOIS [RDAP]",
        "vt.domain" => "查询域名信誉 [VirusTotal]",
        "vt.subdomains" => "查询子域名 [VirusTotal]",
        "vt.resolutions" => "查询历史解析 IP [VirusTotal]",
        "vt.ip" => "查询 IP 信誉与归属 [VirusTotal]",
        "vt.hash" => "查询文件报告 [VirusTotal]",
        "shodan.host" => "查询主机详情 [Shodan API]",
        "cve.details" => "查询 CVE 漏洞详情 [Shodan CVEDB]",
        "hash.identify" => "识别哈希类型 [属性]",
        "email.alias" => "提取用户名部分",
        "email.gravatar" => "查询 Gravatar 资料",
        "email.mxcheck" => "校验邮件域 [MX]",
        "alias.profiles" => "检测多平台社交账号 [用户名]",
        "alias.emails" => "猜测常见邮箱地址",
        "profile.alias" => "从主页链接提取用户名",
        "github.details" => "获取 GitHub 资料详情",
        "github.emails" => "从 GitHub 提交记录提取邮箱",
        "person.split" => "拆分姓与名 [属性]",
        "person.aliases" => "生成常见用户名组合",
        "person.emails" => "猜测企业邮箱模式",
        "phone.info" => "解析归属国家与 E.164 格式",
        "phone.whatsapp" => "生成 WhatsApp 链接",
        "org.domains" => "根据组织名称猜测域名",
        "loc.geocode" => "地理编码查询坐标 [OSM]",
        "loc.map" => "生成地图链接 [OSM]",
        "search.ddg" => "DuckDuckGo 网页搜索",
        "search.wiki" => "查询维基百科摘要",
        "ext.all" => "自动识别全部实体",
        "ext.emails" => "提取电子邮箱 [属性内]",
        "ext.phones" => "提取电话号码 [属性内]",
        "ext.urls" => "提取 URL [属性内]",
        "ext.ips" => "提取 IP 地址 [属性内]",
        "ext.domains" => "提取域名 [属性内]",
        "ext.hashes" => "提取哈希值 [属性内]",
        "ext.crypto" => "提取加密钱包 [属性内]",
        _ => fallback,
    }
}

pub fn tf_desc<'a>(id: &str, fallback: &'a str) -> &'a str {
    if !is_zh() {
        return fallback;
    }
    match id {
        "dns.to_ip" => "解析 A 与 AAAA 记录。",
        "dns.to_mx" => "查询域名对应的邮件服务器。",
        "dns.to_ns" => "查询权威域名服务器。",
        "dns.to_cname" => "查询规范名称（别名目标）。",
        "dns.to_txt" => "以文本实体形式返回 TXT 记录（验证令牌、SPF 等）。",
        "dns.to_spf" => "提取 SPF 允许发信的域名、IP 与网段。",
        "dns.to_dmarc" => "提取 DMARC 策略与报告地址。",
        "dns.to_soa" => "查询起始授权机构（SOA）记录。",
        "dns.ptr" => "PTR 反向解析查询。",
        "dns.common" => "使用设置中的字典爆破常见子域名。",
        "dns.crtsh" => "从 TLS 证书透明度日志（crt.sh）查找子域名。",
        "conv.to_domain" => "提取主机对应的可注册主域名。",
        "conv.to_dnsname" => "将主机名转换为 DNS 名称实体。",
        "conv.to_website" => "通过 HTTPS/HTTP 探测 www 与根主机。",
        "conv.url_parts" => "拆分协议、主机、路径与查询参数为属性，并输出网站实体。",
        "web.title" => "抓取网页并保存标题、状态码、服务器与最终 URL。",
        "web.headers" => "将全部 HTTP 响应头写入属性。",
        "web.emails" => "提取网页中的电子邮箱地址。",
        "web.phones" => "提取网页中的电话号码（tel: 链接与国际格式）。",
        "web.links" => "提取网页中的超链接。",
        "web.domains" => "提取网页链接或引用的其他域名。",
        "web.socials" => "提取网页中的社交媒体主页链接。",
        "web.tech" => "识别服务器软件、CMS、框架、CDN 与统计工具。",
        "web.trackers" => "提取 Google Analytics / GTM / AdSense / Facebook 像素 ID。",
        "web.robots" => "解析 robots.txt 中列出的路径。",
        "web.securitytxt" => "从 /.well-known/security.txt 读取安全联系方式。",
        "web.wayback" => "查询 archive.org 存档的历史 URL。",
        "net.netblock_rdap" => "查询已注册网段、所属机构与滥用联系邮箱。",
        "net.routing" => "查询通告网段与源 AS（RIPEstat）。",
        "net.as_info" => "查询自治系统（AS）所属机构。",
        "net.as_prefixes" => "查询该 AS 通告的所有网段前缀。",
        "net.netblock_ips" => "枚举 IPv4 网段内的所有地址（/24 及更小）。",
        "net.ip_location" => "查询城市、国家与坐标（ipinfo.io）。",
        "net.ip_org" => "查询所有者组织、AS 与主机名（ipinfo.io）。",
        "net.internetdb" => "免费 Shodan InternetDB：开放端口、漏洞与 CPE。",
        "whois.domain" => "查询注册商、日期、状态、联系人与 NS 服务器。",
        "vt.domain" => "检测统计、分类与信誉评分。",
        "vt.subdomains" => "查询 VirusTotal 收录的子域名。",
        "vt.resolutions" => "查询历史 DNS 解析记录。",
        "vt.ip" => "检测结果、AS 所有者与国家。",
        "vt.hash" => "检测结果、文件名、类型与关联哈希。",
        "shodan.host" => "查询端口、横幅/产品、操作系统与漏洞。",
        "cve.details" => "摘要、CVSS、EPSS、KEV 与受影响产品。",
        "hash.identify" => "按长度识别 MD5 / SHA1 / SHA256。",
        "email.alias" => "提取邮箱 @ 前的用户名部分。",
        "email.gravatar" => "查询公开 Gravatar 资料：姓名、账号、地点与头像。",
        "email.mxcheck" => "验证该邮箱域名是否能接收邮件。",
        "alias.profiles" => "在约 17 个平台检测该用户名是否存在。",
        "alias.emails" => "猜测常见邮箱服务商的地址（未验证）。",
        "profile.alias" => "从社交媒体主页链接提取用户名。",
        "github.details" => "查询公开 GitHub 个人/组织资料。",
        "github.emails" => "从公开提交记录中提取作者邮箱。",
        "person.split" => "将姓名拆分为名和姓属性。",
        "person.aliases" => "根据姓名生成可能的用户名组合。",
        "person.emails" => "按常见企业邮箱格式猜测；需先设置 domain 属性。",
        "phone.info" => "标准化电话号码并识别归属国家。",
        "phone.whatsapp" => "生成 wa.me 点击聊天链接。",
        "org.domains" => "根据组织名称猜测并验证可解析的域名。",
        "loc.geocode" => "使用 Nominatim 进行地理编码。",
        "loc.map" => "生成该地点的地图链接。",
        "search.ddg" => "使用 DuckDuckGo 搜索实体值。",
        "search.wiki" => "将维基百科摘要写入属性并输出词条链接。",
        "ext.all" => "从值、属性与备注中提取所有可识别实体。",
        _ => fallback,
    }
}

/// Keeps `Machine.name` untouched as the CLI/lookup key; only translates for display.
pub fn machine_name(name: &str) -> &str {
    if !is_zh() {
        return name;
    }
    match name {
        "Footprint L1 (fast)" => "域名足迹 L1（快速）",
        "Footprint L2 (subdomains)" => "域名足迹 L2（子域名）",
        "Footprint L3 (full infrastructure)" => "域名足迹 L3（完整基础设施）",
        "Company Stalker" => "企业信息收集 (Company Stalker)",
        "Email Investigation" => "邮箱调查 (Email Investigation)",
        "Username Hunt" => "用户名排查 (Username Hunt)",
        "Website Intelligence" => "网站情报 (Website Intelligence)",
        "IP Intelligence" => "IP 情报 (IP Intelligence)",
        "Person Recon" => "人物侦察 (Person Recon)",
        _ => name,
    }
}

pub fn machine_desc<'a>(name: &str, fallback: &'a str) -> &'a str {
    if !is_zh() {
        return fallback;
    }
    match name {
        "Footprint L1 (fast)" => "域名 -> IP、邮件与 NS 服务器、网站、WHOIS，以及 IP 路由与地理定位。",
        "Footprint L2 (subdomains)" => "在 L1 基础上增加子域名发现（证书透明度 + 常见名称）、反向 DNS 与 AS 归属。",
        "Footprint L3 (full infrastructure)" => "在 L2 基础上增加所有 IP 的开放端口、CVE、主机名与归属组织。",
        "Company Stalker" => "域名/网站 -> 邮箱、电话、社交账号与联系人，再追查邮箱背后的资料。",
        "Email Investigation" => "邮箱 -> 域名、用户名、Gravatar 资料，再排查该用户名的社交账号。",
        "Username Hunt" => "别名 -> 在多个平台排查账号，并进一步抓取公开资料。",
        "Website Intelligence" => "网站 -> 标题、技术栈、追踪 ID、联系方式、社交账号与外链域名。",
        "IP Intelligence" => "IP -> 反向 DNS、网段、AS、所有者、位置、开放端口与 CVE。",
        "Person Recon" => "人物 -> 姓名拆分、用户名与邮箱猜测、维基百科，再排查社交账号。",
        _ => fallback,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switches_between_zh_and_en() {
        set(Language::ZhCn);
        assert!(is_zh());
        assert_eq!(t("File"), "文件");
        assert_eq!(etype_name("Domain", "Domain"), "域名");
        #[cfg(target_os = "macos")]
        assert!(t("Save  (Ctrl+S)").contains("Cmd+S"));

        set(Language::En);
        assert!(!is_zh());
        assert_eq!(t("File"), "File");
        #[cfg(target_os = "macos")]
        assert_eq!(t("Save  (Ctrl+S)"), "Save  (Cmd+S)");

        set(Language::ZhCn);
    }
}
