//! The interface's look, as the Android app has it (ui/Theme.kt, ui/Type.kt, ui/Icons.kt): its
//! colours and sizes (points, which are its dp), the Inter type it bundles, and its icons and
//! shapes, drawn at the size they show.

use std::borrow::Cow;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use egui::text::{LayoutJob, TextFormat};
use egui::{Align2, Color32, FontFamily, FontId, Painter, Pos2, Rect, TextureHandle, TextureOptions, Ui, pos2, vec2};
use resvg::tiny_skia;

use crate::icons::Icon;

/// The light interface (Prefs) is on: panels and bars go light grey with dark text.
static LIGHT: AtomicBool = AtomicBool::new(false);

pub fn light() -> bool {
    LIGHT.load(Ordering::Relaxed)
}

pub fn set_light(on: bool) {
    LIGHT.store(on, Ordering::Relaxed);
}

/// The accent a plugin gives the interface (0xRRGGBB with the top byte set), or 0: as measured.
static ACCENT_GIVEN: AtomicU32 = AtomicU32::new(0);

/// The interface's blues: the accent, the Done buttons' and the menus' (0xRRGGBB). Each is drawn in
/// a plugin's accent while one gives it.
const BLUES: [u32; 4] = [0x0076FD, 0x0190FF, 0x0A84FF, 0x007AFF];

/// The accent (0xRRGGBB) as a plugin gives it, or none: the interface's own blues.
pub fn set_accent(rgb: Option<u32>) {
    ACCENT_GIVEN.store(rgb.map_or(0, |rgb| 0xFF00_0000 | (rgb & 0xFF_FFFF)), Ordering::Relaxed);
}

/// `v` (0xAARRGGBB), or the accent a plugin gives where `v` is one of the interface's blues (its
/// alpha kept).
fn recoloured(v: u32) -> u32 {
    recolour(v, ACCENT_GIVEN.load(Ordering::Relaxed))
}

/// `v` (0xAARRGGBB) with `given` (as [`ACCENT_GIVEN`] holds it) in place of the interface's blues.
fn recolour(v: u32, given: u32) -> u32 {
    if given != 0 && BLUES.contains(&(v & 0xFF_FFFF)) { (v & 0xFF00_0000) | (given & 0xFF_FFFF) } else { v }
}

/// A colour the interface shows as the first (0xAARRGGBB) while dark, the second while light.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Themed(pub u32, pub u32);

/// A colour as written: the same either way (0xAARRGGBB), or one for each look.
pub trait Shade: Copy {
    /// The colour now, 0xAARRGGBB.
    fn value(self) -> u32;
}

impl Shade for u32 {
    fn value(self) -> u32 {
        self
    }
}

impl Shade for Themed {
    fn value(self) -> u32 {
        if light() { self.1 } else { self.0 }
    }
}

/// The same colour either way.
impl From<u32> for Themed {
    fn from(v: u32) -> Themed {
        Themed(v, v)
    }
}

/// A colour written 0xAARRGGBB, as the Android app writes them (as it is now, for one with a
/// light look).
pub fn argb(v: impl Shade) -> Color32 {
    let [a, r, g, b] = recoloured(v.value()).to_be_bytes();
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// `a` turned `t` (0..1) of the way to `b`.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgba_premultiplied(ch(a.r(), b.r()), ch(a.g(), b.g()), ch(a.b(), b.b()), ch(a.a(), b.a()))
}

/// The interface's colours (0xAARRGGBB, dark and light) and sizes (points), named as the Android
/// app's `Pc`.
pub mod pc {
    use super::Themed;

    pub const ACCENT: u32 = 0xFF0076FD;
    /// Text and a menu's words: white, nearly black (black for a menu's) on the light interface.
    pub const TEXT: Themed = Themed(0xFFFFFFFF, 0xFF222222);
    pub const MENU_INK: Themed = Themed(0xFFFFFFFF, 0xFF000000);
    pub const BAR: Themed = Themed(0xE61C1C1C, 0xCFE6E6E6);
    pub const BAR_TEXT: Themed = Themed(0xFFAAAAAA, 0xFF3B3B3B);
    pub const BAR_GLYPH: Themed = Themed(0xFFC7C7C7, 0xFF373737);
    pub const BAR_GLYPH_SELECTED: u32 = 0xFF0076FD;
    pub const ACTION_DISC: Themed = Themed(0xFF141414, 0xFFEDEDED);
    pub const ACTION_GLYPH: Themed = Themed(0xFF969696, 0xFF646464);
    pub const COLOR_RING: Themed = Themed(0xFF969696, 0xFF696969);
    pub const BAR_HEIGHT: f32 = 44.0;
    pub const BAR_MARGIN: f32 = 40.0;
    pub const BAR_BUTTON_WIDTH: f32 = 44.0;
    pub const BAR_BUTTON_HEIGHT: f32 = 38.0;
    pub const GALLERY_WIDTH: f32 = 58.0;
    pub const ACTION_DISC_SIZE: f32 = 32.0;
    pub const COLOR_DOT: f32 = 31.0;

    // the bar and the tracks translucent, each straight over what is behind (#2d2d2d and #676767
    // over white; light 235 and 244); the thumbs opaque (#a6a6a6, white on the light look), each
    // with a soft shadow a point below it
    pub const SIDE_BAR: Themed = Themed(0xE7171717, 0xCFE5E5E5);
    pub const SLIDER_TRACK: Themed = Themed(0xC93E3E3E, 0xBFF0F0F0);
    /// A lighter rim round each track, more of what is behind showing through it (150 over white;
    /// light 249).
    pub const SLIDER_RIM: Themed = Themed(0xB96E6E6E, 0xB9F7F7F7);
    pub const SLIDER_RIM_WIDTH: f32 = 0.8;
    /// A hairline round each track's window in the bar, a little darker than the bar (38 against
    /// the dark bar's 45 over white, about 220 against the light bar's 235).
    pub const SLIDER_EDGE: Themed = Themed(0x28000000, 0x10000000);
    pub const SLIDER_EDGE_WIDTH: f32 = 0.5;
    pub const SLIDER_THUMB: Themed = Themed(0xFFA6A6A6, 0xFFFFFFFF);
    /// A value saved on a slider (a notch): a short bar across the track, mid grey and see-through
    /// on either look, so that it shows on the dark track and the light one (119 over the dark
    /// track's 103 and 162 over the light one's 244, over white).
    pub const NOTCH_MARK: u32 = 0xB3808080;
    /// The modify outline and undo and redo: light, the dark look's grey turned over (105, and
    /// about 204 greyed out over the light bar).
    pub const SIDE_GLYPH: Themed = Themed(0xFF969696, 0xFF696969);
    pub const SIDE_GLYPH_DISABLED: Themed = Themed(0x1AFFFFFF, 0x22000000);
    pub const SIDE_BAR_WIDTH: f32 = 51.0;
    pub const SIDE_BAR_HEIGHT: f32 = 519.0;
    pub const SIDE_BAR_CORNER: f32 = 20.0;
    pub const SLIDER_WIDTH: f32 = 40.0;
    pub const SLIDER_HEIGHT: f32 = 170.0;
    pub const SLIDER_CORNER: f32 = 13.0;
    pub const THUMB_WIDTH: f32 = 32.0;
    pub const THUMB_HEIGHT: f32 = 18.0;
    pub const THUMB_INSET: f32 = 4.0;
    pub const MODIFY_SIZE: f32 = 22.5;
    pub const MODIFY_STROKE: f32 = 2.4;
    pub const MODIFY_CORNER: f32 = 6.0;

    pub const GLASS_MENU_EDGE: Themed = Themed(0x24FFFFFF, 0x14000000);

    /// The gaps between the tool buttons and between the action buttons for a bar `width` wide:
    /// the room left after both margins picks one of five steps, or where its two ends would run
    /// into each other (a narrow window), the first tighter one that keeps them apart.
    pub fn bar_gaps(width: f32) -> (f32, f32) {
        let room = width - BAR_MARGIN * 2.0;
        let measured = if room < 435.0 {
            (2.0, 4.0)
        } else if room < 530.0 {
            (8.0, 14.0)
        } else if room < 625.0 {
            (26.0, 14.0)
        } else if room < 730.0 {
            (8.0, 14.0)
        } else {
            (26.0, 14.0)
        };
        let needs = |(tool, action): (f32, f32)| {
            BAR_MARGIN * 2.0 + GALLERY_WIDTH + (BAR_BUTTON_WIDTH + action) * 4.0 + BAR_BUTTON_WIDTH * 5.0 + tool * 4.0
        };
        [measured, (8.0, 14.0)].into_iter().find(|&gaps| needs(gaps) <= width).unwrap_or((2.0, 4.0))
    }
}

/// How long a button takes to light up, and to go back (seconds).
pub const HIGHLIGHT_ON: f32 = 0.067;
pub const HIGHLIGHT_OFF: f32 = 0.15;

/// How lit `id` is (0..1): it lights up fast and goes back more slowly.
pub fn highlight(ctx: &egui::Context, id: egui::Id, on: bool) -> f32 {
    let time = if on { HIGHLIGHT_ON } else { HIGHLIGHT_OFF };
    ctx.animate_value_with_time(id, if on { 1.0 } else { 0.0 }, time)
}

/// Letter spacing that brings Inter to the measured text widths (em).
const TRACKING: f32 = -0.045;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Regular,
    Medium,
    SemiBold,
    Bold,
}

impl Weight {
    fn name(self) -> &'static str {
        match self {
            Weight::Regular => "Inter-Regular",
            Weight::Medium => "Inter-Medium",
            Weight::SemiBold => "Inter-SemiBold",
            Weight::Bold => "Inter-Bold",
        }
    }

    pub fn font(self, size: f32) -> FontId {
        FontId::new(size, FontFamily::Name(self.name().into()))
    }
}

/// Inter's faces (bundled with the Android app, OFL).
pub static INTER_FACES: [(Weight, &[u8]); 4] = [
    (Weight::Regular, include_bytes!("../../android/app/src/main/assets/fonts/Inter-Regular.ttf")),
    (Weight::Medium, include_bytes!("../../android/app/src/main/assets/fonts/Inter-Medium.ttf")),
    (Weight::SemiBold, include_bytes!("../../android/app/src/main/assets/fonts/Inter-SemiBold.ttf")),
    (Weight::Bold, include_bytes!("../../android/app/src/main/assets/fonts/Inter-Bold.ttf")),
 ];

/// Simplified Chinese labels for the desktop interface. Keep the English key so the same source
/// remains easy to compare with the Android interface and upstream terminology.
pub fn translate(text: &str) -> Cow<'_, str> {
    let chinese = match text {
        // Brush behaviour, layer types and setting descriptions.
        "Tip" => "笔尖",
        "Azimuth" => "方位角",
        "Wet mix" => "湿混",
        "Dilution" => "稀释",
        "Charge" => "蓄力",
        "Attack" => "起笔",
        "Pull" => "拖动",
        "Grade" => "等级",
        "Blur" => "模糊",
        "Lightness" => "明度",
        "Darkness" => "暗度",
        "Secondary color" => "辅助颜色",
        "Secondary Color" => "辅助颜色",
        "Bleed" => "渗色",
        "Gradation" => "渐变",
        "Hover" => "悬停",
        "All" => "全部",
        "Smooth" => "平滑",
        "Sharp" => "锐利",
        "Blunt" => "钝化",
        "Stamp" => "印章",
        "Rolling" => "滚动",
        "Cropped" => "裁切",
        "Disabled" => "已禁用",
        "Non-Metallic" => "非金属",
        "Glossy" => "光泽",
        "Matte" => "哑光",
        "Primary" => "主要",
        "Secondary" => "次要",
        "Uncombine" => "取消合并",
        "Edit" => "编辑",
        "Randomise" => "随机化",
        "Settings" => "设置",
        "Make" => "创建",
        "Normal" => "正常",
        "Mine" => "我的",
        "A locked layer can’t be deleted. Unlock it first." => "无法删除已锁定的图层，请先解锁。",
        "An artwork opens zoomed and turned as it was left." => "打开作品时恢复上次关闭时的缩放比例和旋转角度。",
        "A fitted canvas keeps clear of the top bar and the sidebar." => "适应界面的画布会避开顶部栏和侧边栏。",
        "A floating bar of undo, redo, zoom, move and fit for one finger." => "提供单指操作的浮动工具栏，可撤销、重做、缩放、移动和适应画布。",
        "A message names the colour once it stops changing." => "颜色停止变化后显示其名称。",
        "A tap lands where the finger first touched, even if it drifts before lifting." => "即使手指抬起前发生滑动，轻点也会以最初触碰的位置为准。",
        "Plugins" => "插件",
        "Pencil" => "铅笔",
        "Lines" => "线条",
        "Halftone" => "半色调",
        "Reference" => "参考",
        "Shared" => "共享",
        "Assisted" => "辅助",
        "Private" => "私有",
        "Curves" => "曲线",
        "Plain" => "普通",
        "Paper" => "纸张",
        "My brush" => "我的画笔",
        // Additional desktop panels: brush dynamics, settings, selections, transforms and libraries.
        "StreamLine" => "流线平滑",
        "Motion Filtering" => "运动平滑",
        "Expression" => "表达式",
        "Rotation" => "旋转",
        "Scatter" => "散布",
        "Randomized" => "随机",
        "Moving" => "移动",
        "Texturized" => "纹理化",
        "Movement" => "移动方式",
        "Scale" => "缩放",
        "Zoom" => "缩放比例",
        "Depth" => "深度",
        "Brightness" => "亮度",
        "Contrast" => "对比度",
        "3D grain behaviour" => "3D 纹理行为",
        "Blending" => "混合",
        "Flow" => "流量",
        "Automatic" => "自动",
        "Accessibility" => "辅助功能",
        "Licenses" => "许可证",
        "Draw With" => "绘制设备",
        "Freehand" => "自由手绘",
        "Rectangle" => "矩形",
        "Ellipse" => "椭圆",
        "Add" => "添加",
        "Remove" => "移除",
        "Invert" => "反选",
        "Feather" => "羽化",
        "X-Ray" => "透视显示",
        "Selections" => "选区",
        "Freeform" => "自由变换",
        "Uniform" => "等比",
        "Distort" => "扭曲",
        "Warp" => "变形",
        "Snapping" => "吸附",
        "Interpolation" => "插值",
        "Magnetics" => "磁吸",
        "Distance" => "距离",
        "Velocity" => "速度",
        "Nearest" => "最近邻",
        "Bilinear" => "双线性",
        "Bicubic" => "双三次",
        "Hue" => "色相",
        "Saturation" => "饱和度",
        "Apply" => "应用",
        "Cancel" => "取消",
        "Reset" => "重置",
        "Rename" => "重命名",
        "Combine" => "合并",
        "Duplicate" => "创建副本",
        "Recent" => "最近使用",
        "Find" => "查找",
        "Unpin" => "取消固定",
        "Pin" => "固定",
        "Search" => "搜索",
        "Group" => "编组",
        "Merge" => "合并",
        "Unlock" => "解锁",
        "Lock" => "锁定",
        "Clear" => "清除",
        "Darken" => "变暗",
        "Shade" => "阴影",
        "Lighten" => "变亮",
        "Subtract" => "减去",
        "Divide" => "划分",
        "Metallic" => "金属度",
        "Roughness" => "粗糙度",
        "Max" => "最大值",
        "Done" => "完成",
        "GRAPHICS" => "图形处理器",
        // Brush Studio navigation and controls visible in the Windows desktop UI.
        "Stabilization" => "稳定",
        "Taper" => "渐隐",
        "Shape" => "形状",
        "Grain" => "纹理",
        "Rendering" => "渲染",
        "Dynamics" => "动态",
        "Stylus" => "数位笔",
        "Properties" => "属性",
        "Materials" => "材质",
        "Preview" => "预览",
        "Spacing" => "间距",
        "None" => "无",
        "Cut" => "剪切",
        "Copy" => "复制",
        "Paste" => "粘贴",
        "Drawing pad" => "绘画板",
        "Stroke Path" => "笔划路径",
        "Path" => "路径",
        "Jitter" => "抖动",
        "Falloff" => "衰减",
        "Pressure" => "压力",
        "Tilt" => "倾斜",
        "Speed" => "速度",
        "Amount" => "数值",
        "Count" => "数量",
        "Gallery" => "画廊",
        "Actions" => "操作",
        "Adjustments" => "调整",
        "Selection" => "选区",
        "Transform" => "变换",
        "Paint" => "绘画",
        "Smudge" => "涂抹",
        "Erase" => "橡皮擦",
        "Layers" => "图层",
        "Layer" => "图层",
        "Colour" | "Color" => "颜色",
        "Active color" | "Active Color" => "当前颜色",
        "Secondary Color" | "Secondary color" | "Secondary colour" => "辅助颜色",
        "Previous colour" => "上一个颜色",
        "Brush Studio" => "画笔工作室",
        "Brush library" | "Brush Library" => "画笔库",
        "Brush libraries" => "画笔库",
        "Brush set" | "Brush Set" => "画笔集",
        "Brushes" => "画笔",
        "Brush" => "画笔",
        "About this brush" => "关于此画笔",
        "Create new brush" => "新建画笔",
        "Create new set" => "新建画笔集",
        "Delete this brush?" => "删除此画笔？",
        "Delete these brushes?" => "删除这些画笔？",
        "Delete this set and its brushes?" => "删除此画笔集及其中的画笔？",
        "Reset brush" | "Reset this brush?" => "重置画笔",
        "Reset all brush settings" => "重置所有画笔设置",
        "Resetting the brush will bring it back to how it is now. It can't be undone." => {
            "重置画笔将恢复其当前状态。此操作无法撤销。"
        }
        "Brush properties" => "画笔属性",
        "Brush behavior" => "画笔行为",
        "Brush cursor" | "Brush Cursor" => "画笔光标",
        "Brush cursor visibility" => "画笔光标可见性",
        "Brush outline style" => "画笔轮廓样式",
        "Brush scaling" | "Brush Scaling" => "画笔缩放",
        "Link tip sizes" => "关联笔尖尺寸",
        "Stroke path" => "笔划路径",
        "Stroke properties" => "笔划属性",
        "Shape Source" => "形状来源",
        "Shape properties" => "形状属性",
        "Shape filtering" => "形状过滤",
        "Grain Source" => "纹理来源",
        "Grain behavior" => "纹理行为",
        "Grain filtering" => "纹理过滤",
        "Grain follows camera" => "纹理跟随镜头",
        "Rendering mode" => "渲染模式",
        "Wet Mix" | "Wet mix" => "湿混",
        "Wet edges" => "湿边缘",
        "Color dynamics" | "Colour dynamics" => "颜色动态",
        "Pressure & Smoothing" | "Pressure and Smoothing" => "压力与平滑",
        "Pressure taper" => "压力渐隐",
        "Classic taper" => "经典渐隐",
        "Start taper" => "起始渐隐",
        "End taper" => "结束渐隐",
        "Fall off" => "衰减",
        "Input style" => "输入样式",
        "Drawing Pad" => "绘画板",
        "Clear drawing pad" => "清空绘画板",
        "Advanced settings" | "Advanced Settings" => "高级设置",
        "Advanced cursor" => "高级光标",
        "Advanced cursor settings" => "高级光标设置",
        "Size" => "尺寸",
        "Opacity" => "不透明度",
        "Maximum size" => "最大尺寸",
        "Minimum size" => "最小尺寸",
        "Maximum opacity" => "最大不透明度",
        "Minimum opacity" => "最小不透明度",
        "Pressure Minimum" | "Pressure minimum" => "压力下限",
        "Least pressure" => "最小压力",
        "Most pressure" => "最大压力",
        "Estimated pressure" => "估算压力",
        "Finger pressure" => "手指压力",
        "App Pressure Sensitivity" => "应用压力灵敏度",
        "Depth minimum" => "深度下限",
        "Alpha Threshold" => "Alpha 阈值",
        "Alpha Lock is on" => "已启用 Alpha 锁定",
        "Blend mode" | "Blend Mode" => "混合模式",
        "Combine Mode" | "combine mode" => "合并模式",
        "Classic Normal Combine mode" => "经典普通合并模式",
        "Luminance blending" => "亮度混合",
        "Uniform Blending" => "均匀混合",
        "Add a layer" => "添加图层",
        "new layer" => "新建图层",
        "Layer view" => "图层视图",
        "Open Layers" => "打开图层",
        "Layer is hidden" => "图层已隐藏",
        "Layer is locked" => "图层已锁定",
        "Layer cleared" => "已清空图层",
        "Layer copied" => "已复制图层",
        "Layer cut" => "已剪切图层",
        "Layer rasterized" => "已栅格化图层",
        "Group is empty" => "群组为空",
        "Group is hidden" => "群组已隐藏",
        "Group is selected" => "已选中群组",
        "Delete these layers?" => "删除这些图层？",
        "Delete shared layer?" => "删除共享图层？",
        "Locked layer selection" => "锁定图层选择",
        "Background color" | "Background colour" | "background colour" => "背景颜色",
        "Canvas information" => "画布信息",
        "Canvas copied" => "已复制画布",
        "Copy canvas" => "复制画布",
        "New canvas" | "new canvas" => "新建画布",
        "Tap + to start a new canvas" => "点击 + 新建画布",
        "custom canvas" => "自定义画布",
        "Project canvas" => "项目画布",
        "Crop & Resize" => "裁剪与调整大小",
        "Fit Canvas Inside Interface" => "使画布适应界面",
        "Canvas Orientation Memory" => "记忆画布方向",
        "Selection mask visibility" => "选区蒙版可见性",
        "Select All" => "全选",
        "Drawing Guide" => "绘图指南",
        "Edit Drawing Guide" => "编辑绘图指南",
        "Assisted Drawing" => "辅助绘图",
        "Animation Assist" => "动画辅助",
        "Page Assist" => "页面辅助",
        "Time-lapse Recording" => "延时摄影录制",
        "Time-lapse Replay" => "回放延时摄影",
        "Export time-lapse video" => "导出延时摄影视频",
        "Disable Time-lapse" => "停用延时摄影",
        "Frames saved to timeline" => "帧已保存到时间轴",
        "Flip horizontal" => "水平翻转",
        "Flip vertical" => "垂直翻转",
        "Flip X" => "翻转 X",
        "Flip Y" => "翻转 Y",
        "Advanced Mesh" => "高级网格",
        "Hide Submesh" => "隐藏子网格",
        "Show Submesh" => "显示子网格",
        "Show 2D texture" => "显示 2D 纹理",
        "Show both" => "全部显示",
        "Paint through mesh" => "穿透网格绘制",
        "Lock mesh" => "锁定网格",
        "Unlock mesh" => "解锁网格",
        "Mesh is hidden" => "网格已隐藏",
        "Mesh is locked" => "网格已锁定",
        "Import brushes" => "导入画笔",
        "Import from Files" => "从文件导入",
        "Importing brushes" => "正在导入画笔",
        "Brushes added to the library." => "画笔已添加到画笔库。",
        "120 brushes imported." => "已导入 120 个画笔。",
        "Insert a file" => "插入文件",
        "Insert a photo" => "插入照片",
        "Take a photo" => "拍摄照片",
        "Pictures and videos" => "图片与视频",
        "Share Image" => "分享图像",
        "Share Layers" => "分享图层",
        "Share Model" => "分享模型",
        "Share Textures" => "分享纹理",
        "Image Format" => "图像格式",
        "Preferred image format" => "首选图像格式",
        "Preferred file format" => "首选文件格式",
        "Animated GIF" => "动画 GIF",
        "Animated HEVC" => "动画 HEVC",
        "Animated MP4" => "动画 MP4",
        "Animated PNG" => "动画 PNG",
        "PNG Files" => "PNG 文件",
        "Drag and Drop export" => "拖放导出",
        "Text rasterized" => "文字已栅格化",
        "Add text" => "添加文本",
        "Keyboard shortcuts" => "键盘快捷键",
        "Gesture controls" => "手势控制",
        "Feedback Sounds" => "操作反馈音效",
        "Right-hand interface" => "右手模式界面",
        "Size & Opacity sidebar" => "尺寸与不透明度侧边栏",
        "Single Touch Gestures Companion" => "单指手势辅助工具",
        "Tap Assistance - Initial Touch Location Support" => "轻点辅助 - 初始触点位置支持",
        "Touch only" => "仅触控",
        "Touch position offset" => "触控位置偏移",
        "Pen button" | "Pen Button" => "数位笔按键",
        "Pen buttons" => "数位笔按键",
        "Pen second button" => "数位笔第二按键",
        "Tilt angle" => "倾斜角度",
        "Tilt roundness" => "倾斜圆度",
        "Azimuth and barrel roll" => "方位角与笔身旋转",
        "Barrel roll" => "笔身旋转",
        "Color tilt" | "Colour tilt" => "颜色倾斜",
        "Color pressure" | "Colour pressure" => "颜色压力",
        "Color barrel roll" | "Colour barrel roll" => "颜色笔身旋转",
        "Color Description Notifications" => "颜色描述通知",
        "High contrast" => "高对比度",
        "Light interface" => "浅色界面",
        "Screen Size" | "screen size" => "屏幕尺寸",
        "Relative to canvas" => "相对于画布",
        "Relative to screen" => "相对于屏幕",
        "Relative to stroke" => "相对于笔划",
        "Orient to screen" => "相对于屏幕定向",
        "More Options" | "more options" => "更多选项",
        "No results" => "无结果",
        "No filtering" => "无过滤",
        "Improved filtering" => "增强过滤",
        "Classic filtering" => "经典过滤",
        "Motion filtering" | "Motion Filtering" => "运动过滤",
        "Motion Filtering Expression" => "运动过滤表达式",
        "Simplified Undos" => "简化撤销",
        "Reset all" => "全部重置",
        "Turn on" => "开启",
        "Turn Off" | "Turn off" => "关闭",
        "Show while hovering" => "悬停时显示",
        "Show while painting" => "绘制时显示",
        "Show the interface" | "show the interface" => "显示界面",
        "About ProCraft" => "关于 ProCraft",
        "Version " => "版本 ",
        "No code answers to it." => "没有可用于此操作的代码。",
        "Can't save" => "无法保存",
        "Can't import this plugin" => "无法导入此插件",
        "Can't insert it" => "无法插入",
        "This can't be undone." => "此操作无法撤销。",
        "It can't be brought back." => "此内容无法恢复。",
        "This file can't be read." => "无法读取此文件。",
        "This file has no brushes in it." => "此文件中没有画笔。",
        "This picture can't be opened." | "This picture can't be read." => "无法打开此图片。",
        "This video can't be opened." => "无法打开此视频。",
        "This picture couldn't be used. Pick a PNG or a JPEG." => "无法使用此图片。请选择 PNG 或 JPEG 文件。",
        "This sound couldn't be used. On the computer, pick a WAV file." => "无法使用此音频。请在电脑上选择 WAV 文件。",
        "This folder couldn't be used." => "无法使用此文件夹。",
        "Not every artwork can be shown" => "无法显示所有作品",
        "The animation could not be exported." => "无法导出动画。",
        "The palettes couldn't be kept." => "无法保留调色板。",
        "Adjustment applied" => "已应用调整",
        "Delete this library?" => "删除此画笔库？",
        "Remove this plugin?" => "移除此插件？",
        "New reset point?" => "创建新的重置点？",
        "Create new reset point" => "创建新的重置点",
        "Edit Layout" => "编辑布局",
        "Edit lighting & environment" => "编辑灯光与环境",
        "3D Materials" => "3D 材质",
        "3D preview" | "3d preview" => "3D 预览",
        "View in AR" => "在 AR 中查看",
        "Unsupported model features" => "不支持的模型功能",
        "Studio preview" | "studio preview" => "工作室预览",
        "Preview properties" => "预览属性",
        "Preview render" => "预览渲染",
        "Tool Belt" | "tool belt" => "工具栏",
        "Tool Belt corners" => "工具栏圆角",
        "Follow size" => "跟随尺寸",
        "Follow stroke" => "跟随笔划",
        "Maximum Speed Distance" => "最大速度距离",
        "Speed influence" | "Speed Influence" => "速度影响",
        "Rapid undo delay" => "快速撤销延迟",
        "Pressure Scale" => "压力比例",
        "Pressure Roundness" => "压力圆度",
        "Spacing Jitter" => "间距抖动",
        "Count jitter" => "数量抖动",
        "Offset jitter" => "偏移抖动",
        "Depth jitter" => "深度抖动",
        "Blur jitter" => "模糊抖动",
        "Wetness jitter" => "湿度抖动",
        "Stroke color jitter" => "笔划颜色抖动",
        "Stamp color jitter" => "印章颜色抖动",
        "Roughness Source" => "粗糙度来源",
        "Metallic Source" => "金属度来源",
        "Burnt edges" => "焦边",
        "Burnt edges mode" => "焦边模式",
        "Heavy Glaze" => "浓重釉彩",
        "Light Glaze" => "轻薄釉彩",
        "Intense Glaze" => "强烈釉彩",
        "Intense Blending" => "强烈混合",
        "Smudge Pull" => "涂抹拉动",
        "Palette" => "调色板",
        "Active palette" | "Active Palette" => "当前调色板",
        "Assisted Reference" => "辅助参考",
        "Brush extras" => "画笔扩展",
        "Cursor outline" => "光标轮廓",
        "Customize icon" => "自定义图标",
        "Filter Layer" => "滤镜图层",
        "Hover fill" => "悬停填充",
        "How far the pen moves before a brush's speed dynamics count it as fast." => {
            "控制画笔速度动态将笔的移动判定为快速所需的距离。"
        }
        "Insert a private file" => "插入私有文件",
        "Insert a private photo" => "插入私有照片",
        "It goes back to its last reset point, or to how it came. It can't be undone." => {
            "它将恢复到上一个重置点或初始状态。此操作无法撤销。"
        }
        "Jitter Lateral" => "横向抖动",
        "Jitter Linear" => "线性抖动",
        "New artworks don't record their time-lapse." => "新建作品不会录制延时摄影。",
        "Nothing imported yet. Import a .procraft-plugin file to add one." => {
            "尚未导入任何内容。导入 .procraft-plugin 文件以添加插件。"
        }
        "Nothing is drawn there." => "此处没有绘制内容。",
        "Now a plugin" => "新建插件",
        "Paste Private" => "粘贴私有内容",
        "Per brush" => "单支画笔",
        "Preview size" => "预览尺寸",
        "Replace Material Map Content" => "替换材质贴图内容",
        "Return ends the typing" => "按 Enter 键结束输入",
        "Roundness Horizontal Jitter" => "水平圆度抖动",
        "Roundness Vertical Jitter" => "垂直圆度抖动",
        "Several layers are chosen" => "已选中多个图层",
        "Share's formats open" => "分享格式已打开",
        "Shared Reference" => "共享参考",
        "Size compression" => "尺寸压缩",
        "Start Gallery Recovery" => "开始画廊恢复",
        "Strokes made in an adjustment undo together once it is left." => {
            "离开调整面板后，在调整过程中绘制的笔划会一起撤销。"
        }
        "Take a private photo" => "拍摄私有照片",
        "Taper properties" => "渐隐属性",
        "The pair becomes two brushes again, side by side in the set. It can't be undone." => {
            "这对画笔将恢复为画笔集中并排的两支画笔。此操作无法撤销。"
        }
        "This couldn't be removed." => "无法移除此内容。",
        "This works on one layer at a time: choose just one." => "此操作一次只能应用于一个图层：请只选择一个图层。",
        "Those meshes aren't in the same texture set" => "这些网格不属于同一个纹理集",
        "Threshold Amount" => "阈值量",
        "Tip Attachment" => "笔尖附着",
        "Tip animation" => "笔尖动画",
        "Touch properties" => "触控属性",
        "Touch taper" => "触控渐隐",
        "Uncombine these brushes?" => "取消合并这些画笔？",
        "Undo brings them back." => "撤销即可恢复。",
        "Undo, redo, tools and panels click as they are used." => "使用撤销、重做、工具和面板时播放点击音效。",
        "Uniformed Glaze" => "均匀釉彩",
        "Use stamp preview" => "使用印章预览",
        "side bar" => "侧边栏",
        "Set as active" => "设为当前项",
        "2D Grid" => "二维网格",
        "classic square" => "经典方形",
        "classic triangle" => "经典三角形",
        "colour model" => "颜色模型",
        "harmony wheel" => "色彩协调轮",
        "palette swatch" => "调色板色块",
        "size preview stamp" => "尺寸预览印章",
        "adjust mode" | "adjust modes" => "调整模式",
        "Color Fill" => "颜色填充",
        "Color history" => "颜色历史记录",
        "colour bar" => "颜色条",
        "colour disc" => "色盘",
        "Copy & Paste" => "复制与粘贴",
        "Create new palette" => "新建调色板",
        "delete saved selection" => "删除已保存选区",
        "Drawing Guides" => "绘图参考线",
        "Fit to Canvas" => "适应画布",
        "Flip Horizontal" => "水平翻转",
        "Flip Vertical" => "垂直翻转",
        "Grid size" => "网格大小",
        "Guide Options" => "参考线选项",
        "Clear history" | "clear history" => "清空历史记录",
        "Nearest Neighbor" => "最近邻",
        "New from file" => "从文件新建",
        "New from photos" => "从照片新建",
        "New palette from a file" => "从文件新建调色板",
        "New palette from a picture" => "从图片新建调色板",
        "palette name" => "调色板名称",
        "PDF quality" => "PDF 质量",
        "Rotational Symmetry" => "旋转对称",
        "Save & Load" => "保存与加载",
        "save selection" => "保存选区",
        "saved selection" => "已保存选区",
        "Split Complementary" => "分裂互补色",
        "Tap to create vanishing points" => "点击以创建消失点",
        "quick menu" | "quick menus" => "快捷菜单",
        "quick picker" => "快速选择器",
        "selection toolbar" => "选区工具栏",
        "selection overlay" => "选区覆盖层",
        "transform toolbar" => "变换工具栏",
        "hue ring" => "色相环",
        "classic hue" => "经典色相",
        "classic brightness" => "经典亮度",
        "classic saturation" => "经典饱和度",
        "harmony brightness" => "色彩协调亮度",
        "harmony kind" | "harmony kinds" => "色彩协调类型",
        "hex field" => "十六进制输入框",
        "hex pad" => "十六进制面板",
        "luma slider" => "明度滑块",
        "opacity slider" => "不透明度滑块",
        "size slider" => "尺寸滑块",
        "palette view" => "调色板视图",
        "palette menu" => "调色板菜单",
        "palette more" => "更多调色板选项",
        "Restore example palettes" => "恢复示例调色板",
        _ => return Cow::Borrowed(text),
    };
    Cow::Borrowed(chinese)
}

/// Inter (bundled with the Android app, OFL) for all text, egui's own fonts behind it for what it
/// lacks, and the system's behind those for other scripts (read on a thread of their own, put in
/// once read).
pub fn install_fonts(ctx: &egui::Context) {
    ctx.set_fonts(fonts(Vec::new()));
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let system = system_fonts();
        if !system.is_empty() {
            ctx.set_fonts(fonts(system));
            ctx.request_repaint();
        }
    });
}

/// The app's fonts, with `system`'s `(name, font)` after egui's own.
fn fonts(system: Vec<(String, egui::FontData)>) -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    let mut fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    for (name, font) in system {
        fonts.font_data.insert(name.clone(), Arc::new(font));
        if let Some(mono) = fonts.families.get_mut(&FontFamily::Monospace) {
            mono.push(name.clone());
        }
        fallback.push(name);
    }
    for &(weight, bytes) in &INTER_FACES {
        let name = weight.name().to_owned();
        fonts.font_data.insert(name.clone(), Arc::new(egui::FontData::from_static(bytes)));
        let mut family = vec![name];
        family.extend(fallback.iter().cloned());
        fonts.families.insert(FontFamily::Name(weight.name().into()), family);
    }
    fonts
        .families
        .insert(FontFamily::Proportional, [Weight::Regular.name().to_owned()].into_iter().chain(fallback).collect());
    fonts
}

/// A Mac's fonts for the scripts Inter and egui's own lack (as the other systems' below), found by
/// their families through Core Text (where the files are differs from one release to the next):
/// `(name, font)` each, a collection's own face of the family.
#[cfg(target_os = "macos")]
fn system_fonts() -> Vec<(String, egui::FontData)> {
    const FAMILIES: [&str; 5] =
        ["PingFang SC", "Hiragino Sans GB", "Apple SD Gothic Neo", "Arial Unicode MS", "Apple Symbols"];
    let mut read: Vec<(std::path::PathBuf, String)> = Vec::new();
    FAMILIES
        .iter()
        .filter_map(|family| {
            let (file, face) = core_text::font_file(family)?;
            // two families in one face are read once
            if read.contains(&(file.clone(), face.clone())) {
                return None;
            }
            let bytes = std::fs::read(&file).ok()?;
            // its face in a collection, by its PostScript name
            let index = swash::FontDataRef::new(&bytes)
                .and_then(|data| {
                    data.fonts().position(|font| {
                        let name = font.localized_strings().find_by_id(swash::StringId::PostScript, None);
                        name.is_some_and(|name| name.to_string() == face)
                    })
                })
                .and_then(|i| u32::try_from(i).ok())
                .unwrap_or(0);
            read.push((file, face));
            let mut font = egui::FontData::from_owned(bytes);
            font.index = index;
            Some((format!("system {family}"), font))
        })
        .collect()
}

/// Core Text's calls for the fonts' files, unsafe as the system's are.
#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
mod core_text {
    use std::path::PathBuf;

    use objc2_core_foundation::{CFString, CFURL};
    use objc2_core_text::{CTFont, kCTFontURLAttribute};

    /// The file of the font family `family` and the PostScript name of its face, if the system
    /// has it (asked for one it lacks, Core Text gives another family).
    pub fn font_file(family: &str) -> Option<(PathBuf, String)> {
        // SAFETY: no matrix (the font as it is); the attribute asked of it is its file's URL
        unsafe {
            let font = CTFont::with_name(&CFString::from_str(family), 12.0, std::ptr::null());
            if font.family_name().to_string() != family {
                return None;
            }
            let url = font.attribute(kCTFontURLAttribute)?.downcast::<CFURL>().ok()?;
            Some((url.to_file_path()?, font.post_script_name().to_string()))
        }
    }
}

/// The system's fonts for the scripts Inter and egui's own lack (Chinese, Japanese, Korean,
/// Arabic, Hebrew, Indic, Thai, ...), those of them it has: names (a brush's from another app,
/// an artwork's typed in any language) shown as written. `(name, font)` each.
#[cfg(not(target_os = "macos"))]
fn system_fonts() -> Vec<(String, egui::FontData)> {
    #[cfg(windows)]
    let (dir, files): (std::path::PathBuf, &[&str]) = (
        std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts"),
        &[
            "msyh.ttc",
            "malgun.ttf",
            "segoeui.ttf",
            "Nirmala.ttc",
            "LeelawUI.ttf",
            "ebrima.ttf",
            "gadugi.ttf",
            "seguisym.ttf",
        ],
    );
    #[cfg(unix)]
    let (dir, files): (std::path::PathBuf, &[&str]) = (
        std::path::PathBuf::from("/usr/share/fonts"),
        &[
            "opentype/noto/NotoSansCJK-Regular.ttc",
            "noto-cjk/NotoSansCJK-Regular.ttc",
            "google-noto-cjk/NotoSansCJK-Regular.ttc",
            "truetype/droid/DroidSansFallbackFull.ttf",
            "truetype/noto/NotoSansArabic-Regular.ttf",
            "truetype/noto/NotoSansHebrew-Regular.ttf",
            "truetype/noto/NotoSansDevanagari-Regular.ttf",
            "truetype/noto/NotoSansThai-Regular.ttf",
            "truetype/dejavu/DejaVuSans.ttf",
        ],
    );
    #[cfg(not(any(windows, unix)))]
    let (dir, files): (std::path::PathBuf, &[&str]) = (std::path::PathBuf::new(), &[]);
    files
        .iter()
        .filter_map(|file| {
            let bytes = std::fs::read(dir.join(file)).ok()?;
            // a collection's first face (each of these has its regular weight first)
            Some((format!("system {file}"), egui::FontData::from_owned(bytes)))
        })
        .collect()
}

/// Text in runs of weights, `size` points, placed by `align` at `at`; returns where it went.
pub fn text_runs(
    painter: &Painter,
    at: Pos2,
    align: Align2,
    runs: &[(&str, Weight)],
    size: f32,
    colour: Color32,
) -> Rect {
    tracked_runs(painter, at, align, runs, size, colour, TRACKING)
}

/// The tracking (em) that brings the face to the measured widths of rows' labels near 15 points,
/// where [`TRACKING`] (set over 18-24 point labels) draws them narrower.
pub const ROW_TRACKING: f32 = -0.024;

/// Text of one weight, its letters `tracking` em apart; see [`text_runs`].
#[allow(clippy::too_many_arguments)]
pub fn text_tracked(
    painter: &Painter,
    at: Pos2,
    align: Align2,
    text: &str,
    size: f32,
    weight: Weight,
    colour: Color32,
    tracking: f32,
) -> Rect {
    tracked_runs(painter, at, align, &[(text, weight)], size, colour, tracking)
}

fn tracked_runs(
    painter: &Painter,
    at: Pos2,
    align: Align2,
    runs: &[(&str, Weight)],
    size: f32,
    colour: Color32,
    tracking: f32,
) -> Rect {
    let mut job = LayoutJob::default();
    for (text, weight) in runs {
        let format = TextFormat {
            font_id: weight.font(size),
            color: colour,
            extra_letter_spacing: tracking * size,
            ..Default::default()
        };
        job.append(translate(text).as_ref(), 0.0, format);
    }
    let galley = painter.layout_job(job);
    let rect = align.anchor_size(at, galley.size());
    painter.galley(rect.min, galley, colour);
    rect
}

/// Text of one weight, `size` points, wrapped `width` wide, laid out to be drawn.
pub fn wrapped(
    painter: &Painter,
    text: &str,
    size: f32,
    weight: Weight,
    colour: Color32,
    width: f32,
) -> Arc<egui::Galley> {
    let mut job = LayoutJob::default();
    let format = TextFormat {
        font_id: weight.font(size),
        color: colour,
        extra_letter_spacing: TRACKING * size,
        ..Default::default()
    };
    job.append(translate(text).as_ref(), 0.0, format);
    job.wrap.max_width = width;
    painter.layout_job(job)
}

/// Text wrapped `width` wide with its lines centred (about x = 0 where it is drawn) and
/// `line_height` apart.
pub fn wrapped_centred(
    painter: &Painter,
    text: &str,
    size: f32,
    weight: Weight,
    colour: Color32,
    width: f32,
    line_height: f32,
) -> Arc<egui::Galley> {
    let mut job = LayoutJob::default();
    let format = TextFormat {
        font_id: weight.font(size),
        color: colour,
        extra_letter_spacing: TRACKING * size,
        line_height: Some(line_height),
        ..Default::default()
    };
    job.append(translate(text).as_ref(), 0.0, format);
    job.wrap.max_width = width;
    job.halign = egui::Align::Center;
    painter.layout_job(job)
}

/// How far across (points) the pointer has gone since the last frame while held on `response`, a
/// slider; `held` keeps which slider is held and where the pointer was.
pub fn dragged_by(held: &mut Option<(egui::Id, f32)>, response: &egui::Response) -> f32 {
    match response.interact_pointer_pos().filter(|_| response.is_pointer_button_down_on()) {
        Some(p) => {
            let moved = match *held {
                Some((id, x)) if id == response.id => p.x - x,
                _ => 0.0,
            };
            *held = Some((response.id, p.x));
            moved
        }
        None => {
            if held.is_some_and(|(id, _)| id == response.id) {
                *held = None;
            }
            0.0
        }
    }
}

/// How wide `text` of one weight is at `size` points, as [`text`] draws it.
pub fn text_width(painter: &Painter, text: &str, size: f32, weight: Weight) -> f32 {
    let mut job = LayoutJob::default();
    let format = TextFormat { font_id: weight.font(size), extra_letter_spacing: TRACKING * size, ..Default::default() };
    job.append(translate(text).as_ref(), 0.0, format);
    painter.layout_job(job).size().x
}

/// Text of one weight; see [`text_runs`].
pub fn text(
    painter: &Painter,
    at: Pos2,
    align: Align2,
    text: &str,
    size: f32,
    weight: Weight,
    colour: Color32,
) -> Rect {
    text_runs(painter, at, align, &[(text, weight)], size, colour)
}

/// The whole of a texture.
const ALL: Rect = Rect { min: pos2(0.0, 0.0), max: pos2(1.0, 1.0) };

/// Icons and shapes drawn for the screen's density, kept until it changes.
#[derive(Default)]
pub struct Look {
    icons: HashMap<(&'static str, u32), TextureHandle>,
    /// Icons a plugin draws (path data on the icons' grid), by it and their size in pixels.
    path_icons: HashMap<(String, u32), TextureHandle>,
    /// Each drawn shape's texture and what it was drawn from.
    shapes: HashMap<&'static str, (u64, TextureHandle)>,
    /// How many times as big as its points what is drawn on a layer shows, where that isn't 1: a
    /// part of the interface a plugin sizes. Its icons and shapes are drawn for the pixels they
    /// show on.
    zooms: HashMap<egui::LayerId, f32>,
}

impl Look {
    /// What is drawn on `layer` from now on shows `zoom` times as big as its points (1: as they
    /// are).
    pub fn set_zoom(&mut self, layer: egui::LayerId, zoom: f32) {
        if zoom == 1.0 {
            self.zooms.remove(&layer);
        } else {
            self.zooms.insert(layer, zoom);
        }
    }

    /// How many pixels a point of what `ui` draws shows on.
    fn pixels_per_point(&self, ui: &Ui) -> f32 {
        let ppp = ui.ctx().pixels_per_point();
        self.zooms.get(&ui.layer_id()).map_or(ppp, |zoom| ppp * zoom)
    }

    /// `icon` shown `width` points across (its frame scaled to it), centred at `centre`, in `colour`.
    pub fn icon(&mut self, ui: &Ui, icon: &Icon, centre: Pos2, width: f32, colour: Color32) {
        self.icon_on(ui, ui.painter(), icon, centre, width, colour);
    }

    /// [`Look::icon`] drawn with `painter`, within what it clips to.
    pub fn icon_on(&mut self, ui: &Ui, painter: &Painter, icon: &Icon, centre: Pos2, width: f32, colour: Color32) {
        let ppp = self.pixels_per_point(ui);
        let px = (width * ppp).round().max(1.0) as u32;
        let texture = self
            .icons
            .entry((icon.name, px))
            .or_insert_with(|| ui.ctx().load_texture(icon.name, raster_icon(icon, px), TextureOptions::LINEAR));
        let height = width * icon.height / icon.width;
        painter.image(texture.id(), Rect::from_center_size(centre, vec2(width, height)), ALL, colour);
    }

    /// A plugin's icon, SVG path data on the interface icons' 24-unit grid (as the core checked and
    /// wrote it), filled even-odd to fill `rect`, in `colour`.
    pub fn path_icon(&mut self, ui: &Ui, d: &str, rect: Rect, colour: Color32) {
        let ppp = self.pixels_per_point(ui);
        let px = (rect.width() * ppp).round().max(1.0) as u32;
        let texture = self.path_icons.entry((d.to_owned(), px)).or_insert_with(|| {
            let icon = Icon { name: "plugin icon", width: 24.0, height: 24.0, parts: &[] };
            let svg = format!(r##"<path d="{d}" fill="#fff" fill-rule="evenodd"/>"##);
            ui.ctx().load_texture("plugin icon", raster_svg(&icon, &svg, px), TextureOptions::LINEAR)
        });
        ui.painter().image(texture.id(), rect, ALL, colour);
    }

    /// `icon` stretched to fill `rect` (drawn as wide as it, then squeezed or stretched to its
    /// height), in `colour`.
    pub fn icon_in(&mut self, ui: &Ui, icon: &Icon, rect: Rect, colour: Color32) {
        let ppp = self.pixels_per_point(ui);
        let px = (rect.width() * ppp).round().max(1.0) as u32;
        let texture = self
            .icons
            .entry((icon.name, px))
            .or_insert_with(|| ui.ctx().load_texture(icon.name, raster_icon(icon, px), TextureOptions::LINEAR));
        ui.painter().image(texture.id(), rect, ALL, colour);
    }

    /// A shape drawn by `draw` (into a pixmap of `rect` at the screen's density, scaled so its
    /// units are points from `rect`'s corner), kept as `slot` until `key` changes.
    pub fn shape(
        &mut self,
        ui: &Ui,
        slot: &'static str,
        key: impl Hash,
        rect: Rect,
        draw: impl FnOnce(&mut tiny_skia::Pixmap, tiny_skia::Transform),
    ) {
        let ppp = self.pixels_per_point(ui);
        let (w, h) = ((rect.width() * ppp).ceil().max(1.0) as u32, (rect.height() * ppp).ceil().max(1.0) as u32);
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        // drawn again when the interface turns light or dark
        (key, w, h, light()).hash(&mut hasher);
        let hash = hasher.finish();
        let fresh = self.shapes.get(slot).is_none_or(|(at, _)| *at != hash);
        if fresh && let Some(mut pixmap) = tiny_skia::Pixmap::new(w, h) {
            draw(&mut pixmap, tiny_skia::Transform::from_scale(ppp, ppp));
            let image = egui::ColorImage::from_rgba_premultiplied([w as usize, h as usize], pixmap.data());
            match self.shapes.get_mut(slot) {
                Some((at, texture)) => {
                    texture.set(image, TextureOptions::LINEAR);
                    *at = hash;
                }
                None => {
                    let texture = ui.ctx().load_texture(slot, image, TextureOptions::LINEAR);
                    self.shapes.insert(slot, (hash, texture));
                }
            }
        }
        if let Some((_, texture)) = self.shapes.get(slot) {
            let shown = Rect::from_min_size(rect.min, vec2(w as f32, h as f32) / ppp);
            ui.painter().image(texture.id(), shown, ALL, Color32::WHITE);
        }
    }
}

/// `icon` drawn white `px` pixels across.
fn raster_icon(icon: &Icon, px: u32) -> egui::ColorImage {
    let mut svg = String::new();
    for part in icon.parts {
        if part.fill {
            let rule = if part.even_odd { "evenodd" } else { "nonzero" };
            svg.push_str(&format!(r##"<path d="{}" fill="#fff" fill-rule="{rule}"/>"##, part.d));
        }
        if part.stroke > 0.0 {
            svg.push_str(&format!(
                r##"<path d="{}" fill="none" stroke="#fff" stroke-width="{}" stroke-linecap="round" stroke-linejoin="round"/>"##,
                part.d, part.stroke
            ));
        }
    }
    raster_svg(icon, &svg, px)
}

/// The SVG elements `parts`, drawn in `icon`'s frame, `px` pixels across.
fn raster_svg(icon: &Icon, parts: &str, px: u32) -> egui::ColorImage {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {} {}">{parts}</svg>"#,
        icon.width, icon.height
    );
    let ph = ((px as f32) * icon.height / icon.width).round().max(1.0) as u32;
    let drawn = resvg::usvg::Tree::from_str(&svg, &resvg::usvg::Options::default()).ok().and_then(|tree| {
        let mut pixmap = tiny_skia::Pixmap::new(px, ph)?;
        let scale = px as f32 / icon.width;
        resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
        Some(pixmap)
    });
    match drawn {
        Some(p) => egui::ColorImage::from_rgba_premultiplied([px as usize, ph as usize], p.data()),
        None => egui::ColorImage::filled([1, 1], Color32::TRANSPARENT),
    }
}

/// A rounded rectangle's outline: corners `[top left, top right, bottom right, bottom left]`.
pub fn round_rect(pb: &mut tiny_skia::PathBuilder, r: Rect, [tl, tr, br, bl]: [f32; 4]) {
    // the control points' share of a quarter circle's radius
    const K: f32 = 0.552_284_8;
    let (x0, y0, x1, y1) = (r.left(), r.top(), r.right(), r.bottom());
    pb.move_to(x0 + tl, y0);
    pb.line_to(x1 - tr, y0);
    pb.cubic_to(x1 - tr + tr * K, y0, x1, y0 + tr - tr * K, x1, y0 + tr);
    pb.line_to(x1, y1 - br);
    pb.cubic_to(x1, y1 - br + br * K, x1 - br + br * K, y1, x1 - br, y1);
    pb.line_to(x0 + bl, y1);
    pb.cubic_to(x0 + bl - bl * K, y1, x0, y1 - bl + bl * K, x0, y1 - bl);
    pb.line_to(x0, y0 + tl);
    pb.cubic_to(x0, y0 + tl - tl * K, x0 + tl - tl * K, y0, x0 + tl, y0);
    pb.close();
}

/// Fills `path` in `colour`, even-odd.
pub fn fill(pixmap: &mut tiny_skia::Pixmap, path: Option<tiny_skia::Path>, colour: Color32, at: tiny_skia::Transform) {
    let Some(path) = path else { return };
    let mut paint = tiny_skia::Paint::default();
    let [r, g, b, a] = colour.to_srgba_unmultiplied();
    paint.set_color_rgba8(r, g, b, a);
    paint.anti_alias = true;
    pixmap.fill_path(&path, &paint, tiny_skia::FillRule::EvenOdd, at, None);
}

/// A cubic Bézier easing from (0, 0) to (1, 1) through (`x1`, `y1`) and (`x2`, `y2`), as CSS and
/// Compose give them, at `t`.
/// A spring settling over its own time (`seconds`, as damped as `damping`, starting at
/// `velocity`), as the Android app's (ui/Motion.kt, Spring): how far along it is at `fraction`
/// (0..1) of that time, overshooting while it is under-damped.
pub fn spring(seconds: f32, damping: f32, velocity: f32, fraction: f32) -> f32 {
    if fraction >= 1.0 {
        return 1.0;
    }
    let z = f64::from(damping).max(0.01);
    let v = f64::from(velocity);
    // how far from its end it can still be at time `t` at frequency `w`
    let envelope = |w: f64, t: f64| {
        if z < 1.0 {
            let wd = w * (1.0 - z * z).sqrt();
            let c2 = (v - z * w) / wd;
            (1.0 + c2 * c2).sqrt() * (-z * w * t).exp()
        } else if z == 1.0 {
            (1.0 + (v - w).abs() * t) * (-w * t).exp()
        } else {
            let s = (z * z - 1.0).sqrt();
            let (r1, r2) = (-w * (z - s), -w * (z + s));
            let c1 = (v + r2) / (r1 - r2);
            c1.abs() * (r1 * t).exp() + (-1.0 - c1).abs() * (r2 * t).exp()
        }
    };
    // the slowest frequency that is within a thousandth of its end by the time given
    let seconds = f64::from(seconds);
    let (mut lo, mut hi) = (0.01, 2000.0);
    for _ in 0..60 {
        let mid = (lo + hi) / 2.0;
        if envelope(mid, seconds) > 1e-3 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let (w, t) = (hi, f64::from(fraction.max(0.0)) * seconds);
    let off = if z < 1.0 {
        let wd = w * (1.0 - z * z).sqrt();
        (-z * w * t).exp() * (-(wd * t).cos() + (v - z * w) / wd * (wd * t).sin())
    } else if z == 1.0 {
        (-1.0 + (v - w) * t) * (-w * t).exp()
    } else {
        let s = (z * z - 1.0).sqrt();
        let (r1, r2) = (-w * (z - s), -w * (z + s));
        let c1 = (v + r2) / (r1 - r2);
        c1 * (r1 * t).exp() + (-1.0 - c1) * (r2 * t).exp()
    };
    (1.0 + off) as f32
}

pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let curve = |a: f32, b: f32, s: f32| 3.0 * a * s * (1.0 - s).powi(2) + 3.0 * b * s * s * (1.0 - s) + s.powi(3);
    let slope =
        |a: f32, b: f32, s: f32| 3.0 * a * (1.0 - s).powi(2) + 6.0 * (b - a) * s * (1.0 - s) + 3.0 * (1.0 - b) * s * s;
    // where along the curve x is t: Newton's method, then halving if that didn't settle
    let mut s = t;
    for _ in 0..8 {
        let (dx, d) = (curve(x1, x2, s) - t, slope(x1, x2, s));
        if dx.abs() < 1e-5 || d.abs() < 1e-6 {
            break;
        }
        s = (s - dx / d).clamp(0.0, 1.0);
    }
    if (curve(x1, x2, s) - t).abs() >= 1e-4 {
        let (mut lo, mut hi) = (0.0f32, 1.0f32);
        for _ in 0..24 {
            s = (lo + hi) / 2.0;
            if curve(x1, x2, s) < t {
                lo = s;
            } else {
                hi = s;
            }
        }
    }
    curve(y1, y2, s)
}

#[cfg(test)]
mod tests {
    use super::{pc, recolour, spring};

    #[test]
    fn a_plugin_s_accent_takes_the_place_of_the_blues_only() {
        let red = 0xFF00_0000 | 0xFD0000;
        // none given: as measured
        assert_eq!(recolour(pc::ACCENT, 0), pc::ACCENT);
        // the accent, a Done button's blue, a see-through accent; not a grey or a near blue
        assert_eq!(recolour(pc::ACCENT, red), 0xFFFD0000);
        assert_eq!(recolour(0xFF0190FF, red), 0xFFFD0000);
        assert_eq!(recolour(0x800076FD, red), 0x80FD0000);
        assert_eq!(recolour(0xFF262626, red), 0xFF262626);
        assert_eq!(recolour(0xFF0076FE, red), 0xFF0076FE);
    }

    #[test]
    fn the_top_bars_ends_never_meet_and_a_wide_enough_window_keeps_its_measured_step() {
        assert_eq!(pc::bar_gaps(720.0), (8.0, 14.0));
        assert_eq!(pc::bar_gaps(1200.0), (26.0, 14.0));
        // the step for this width has gaps of 26 and 14, which would take 694
        assert_eq!(pc::bar_gaps(650.0), (8.0, 14.0));
        assert_eq!(pc::bar_gaps(610.0), (2.0, 4.0));
        for width in 558..2000 {
            let width = width as f32;
            let (tool, action) = pc::bar_gaps(width);
            let needs = pc::BAR_MARGIN * 2.0
                + pc::GALLERY_WIDTH
                + (pc::BAR_BUTTON_WIDTH + action) * 4.0
                + pc::BAR_BUTTON_WIDTH * 5.0
                + tool * 4.0;
            assert!(needs <= width, "{width}");
        }
    }

    /// The grey (0..255) `top` (0xAARRGGBB, a grey) shows over an `under` grey.
    fn over(top: u32, under: f32) -> f32 {
        let [a, g, ..] = top.to_be_bytes();
        let a = f32::from(a) / 255.0;
        f32::from(g) * a + under * (1.0 - a)
    }

    #[test]
    fn a_saved_value_s_mark_shows_on_the_track_in_either_look() {
        for track in [pc::SLIDER_TRACK.0, pc::SLIDER_TRACK.1] {
            // over the white canvas, the black surround and a mid grey
            for behind in [255.0, 0.0, 128.0] {
                let under = over(track, behind);
                let mark = over(pc::NOTCH_MARK, under);
                assert!((mark - under).abs() >= 15.0, "{track:x} over {behind}: {mark} on {under}");
            }
        }
        // as measured over white: 119 on the dark track's 103, 162 on the light one's 244
        let (dark, light) = (over(pc::SLIDER_TRACK.0, 255.0), over(pc::SLIDER_TRACK.1, 255.0));
        assert!((dark - 103.0).abs() < 2.0 && (over(pc::NOTCH_MARK, dark) - 119.0).abs() < 2.0);
        assert!((light - 244.0).abs() < 2.0 && (over(pc::NOTCH_MARK, light) - 162.0).abs() < 2.0);
    }

    #[test]
    fn the_side_bar_s_tracks_thumbs_and_glyphs_are_as_measured_in_either_look() {
        // over white: the rims 150 and 249, the hairlines round the windows 38 and about 220
        for (light, rim, edge) in [(false, 150.0, 38.0), (true, 249.0, 220.0)] {
            let pick = |c: super::Themed| if light { c.1 } else { c.0 };
            let (bar, track) = (over(pick(pc::SIDE_BAR), 255.0), over(pick(pc::SLIDER_TRACK), 255.0));
            let shown = over(pick(pc::SLIDER_RIM), 255.0);
            assert!((shown - rim).abs() < 2.0 && shown > track + 4.0, "{light}: rim {shown}");
            let shown = over(pick(pc::SLIDER_EDGE), bar);
            assert!((shown - edge).abs() < 3.0 && shown < bar - 5.0, "{light}: edge {shown}");
        }
        // light: a white thumb, and the dark look's glyph grey turned over; greyed out, about 204
        assert_eq!(pc::SLIDER_THUMB.1, 0xFFFFFFFF);
        assert_eq!(pc::SIDE_GLYPH.1 & 0xFF, 0xFF - (pc::SIDE_GLYPH.0 & 0xFF));
        assert!((over(pc::SIDE_GLYPH_DISABLED.1, over(pc::SIDE_BAR.1, 255.0)) - 204.0).abs() < 2.0);
    }

    #[test]
    fn a_spring_starts_still_overshoots_and_settles() {
        assert!(spring(0.3, 0.75, 0.0, 0.0).abs() < 1e-3);
        assert!((spring(0.3, 0.75, 0.0, 0.999) - 1.0).abs() < 0.01);
        assert_eq!(spring(0.3, 0.75, 0.0, 1.0), 1.0);
        // under-damped, it goes past its end on the way
        assert!((0..100).any(|i| spring(0.3, 0.75, 0.0, i as f32 / 100.0) > 1.0));
        // damped enough, it doesn't
        assert!((0..100).all(|i| spring(0.3, 1.2, 0.0, i as f32 / 100.0) <= 1.0));
    }
}
