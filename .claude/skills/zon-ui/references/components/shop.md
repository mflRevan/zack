# Shop

```tsx
import { Accordion, AccordionItem, AccordionPanel, AccordionTrigger, AspectRatio, Breadcrumb, Button, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader, DrawerTitle, Empty, EmptyActions, EmptyDescription, EmptyMedia, EmptyTitle, Eyebrow, Field, FieldError, FieldItem, FieldLabel, Fieldset, FieldsetLegend, Form, Heading, Index, Input, Label, Lightbox, LightboxTrigger, Mono, NumberField, NumberRoll, Progress, Radio, RadioGroup, Tag, Text, ToggleGroup, ToggleGroupItem, TwoTone, fromMinorUnits, useLocale } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { CircleCheckIcon, MaximizeIcon, RotateCcwIcon, ShoppingBagIcon, StoreIcon, TruckIcon } from "lucide-react";
import * as React from "react";

const CURRENCY = "EUR";

/** Delivery costs this much below FREE_FROM; pickup at the studio is free. Both in cents. */
const DELIVERY_FEE = 690;

const FREE_FROM = 8000;

type Shape = "bowl" | "cup" | "vase" | "plate" | "jug" | "mug";

type Category = "dining" | "drinking" | "vessels";

const categories: { value: Category | "all"; label: string }[] = [
  { value: "all", label: "All" },
  { value: "dining", label: "Dining" },
  { value: "drinking", label: "Drinking" },
  { value: "vessels", label: "Vessels" },
];

/**
 * The glazes, each with the tone the studio pictures are drawn in. The swatch beside a glaze's
 * name is the one place colour appears: it tells the glazes apart, always with the name.
 */
const glazes: Record<string, string> = {
  Ash: "#b9b5ae",
  Oat: "#e0d7c6",
  Slate: "#596066",
  Celadon: "#b3c2b5",
};

interface Product {
  id: string;
  /** The studio's own code for the piece, set in mono. */
  sku: string;
  name: string;
  /** The one line under the name: clay and finish. */
  line: string;
  category: Category;
  /** Price in cents, for the smallest size. */
  price: number;
  shape: Shape;
  clay: "Stoneware" | "Porcelain";
  glazes: string[];
  /** Sizes and what each adds to the price, in cents. */
  sizes?: { value: string; label: string; extra: number }[];
  /** Size or capacity when there is one size. */
  measure?: string;
  tag?: { label: string; variant?: "muted"; tone?: "warning" };
  about: string;
  care: string;
}

const products: Product[] = [
  {
    id: "bowl",
    sku: "SL-101",
    name: "Breakfast bowl",
    line: "Stoneware, dipped glaze",
    category: "dining",
    price: 3200,
    shape: "bowl",
    clay: "Stoneware",
    glazes: ["Ash", "Oat", "Slate"],
    sizes: [
      { value: "14", label: "14 cm", extra: 0 },
      { value: "17", label: "17 cm", extra: 600 },
    ],
    about:
      "Thrown on the wheel and trimmed with a low foot, deep enough for porridge or soup. The glaze stops short of the foot, where the bare clay shows.",
    care: "Dishwasher and microwave safe. Hand-washing keeps the glaze bright longer.",
  },
  {
    id: "cup",
    sku: "SL-204",
    name: "Tea cup",
    line: "Porcelain, no handle",
    category: "drinking",
    price: 2400,
    shape: "cup",
    clay: "Porcelain",
    glazes: ["Ash", "Celadon"],
    measure: "About 200 ml",
    tag: { label: "Few left", tone: "warning" },
    about: "Holds about 200 ml and sits warm in the hand. The foot is left unglazed.",
    care: "Dishwasher safe. Not for the microwave: the rim is thin.",
  },
  {
    id: "vase",
    sku: "SL-307",
    name: "Bud vase",
    line: "Stoneware, matte",
    category: "vessels",
    price: 2800,
    shape: "vase",
    clay: "Stoneware",
    glazes: ["Oat", "Slate"],
    measure: "18 cm tall",
    about: "A narrow neck for one or two stems. Glazed inside, so it holds water.",
    care: "Rinse by hand. A bottle brush reaches the shoulder.",
  },
  {
    id: "plate",
    sku: "SL-112",
    name: "Dinner plate",
    line: "Stoneware, satin glaze",
    category: "dining",
    price: 3600,
    shape: "plate",
    clay: "Stoneware",
    glazes: ["Ash", "Oat", "Slate"],
    sizes: [
      { value: "22", label: "22 cm", extra: 0 },
      { value: "27", label: "27 cm", extra: 800 },
    ],
    about: "A wide, shallow rim that stacks well. Satin, so knives leave few marks.",
    care: "Dishwasher and microwave safe.",
  },
  {
    id: "jug",
    sku: "SL-315",
    name: "Serving jug",
    line: "Stoneware, pulled spout",
    category: "vessels",
    price: 5400,
    shape: "jug",
    clay: "Stoneware",
    glazes: ["Ash", "Slate"],
    measure: "About 1 litre",
    tag: { label: "Made to order", variant: "muted" },
    about: "About a litre, with a spout that pours without dripping. Made to order in three weeks.",
    care: "Dishwasher safe. Pour hot drinks with the handle, not the body.",
  },
  {
    id: "mug",
    sku: "SL-210",
    name: "Everyday mug",
    line: "Stoneware, pulled handle",
    category: "drinking",
    price: 2900,
    shape: "mug",
    clay: "Stoneware",
    glazes: ["Oat", "Slate", "Celadon"],
    measure: "About 300 ml",
    about: "A straight mug for 300 ml with a handle wide enough for three fingers.",
    care: "Dishwasher and microwave safe.",
  },
];

const productById = (id: string) => products.find((p) => p.id === id) ?? products[0]!;

interface Line {
  /** Product, glaze and size: the same piece in another glaze is another line. */
  key: string;
  productId: string;
  glaze: string;
  size?: string;
  quantity: number;
}

const lineKey = (productId: string, glaze: string, size?: string) => [productId, glaze, size ?? ""].join(":");

function unitPrice(line: Pick<Line, "productId" | "size">) {
  const product = productById(line.productId);
  const size = product.sizes?.find((s) => s.value === line.size);
  return product.price + (size?.extra ?? 0);
}

function variantLabel(line: Pick<Line, "productId" | "glaze" | "size">) {
  const size = productById(line.productId).sizes?.find((s) => s.value === line.size);
  return [line.glaze, size?.label].filter(Boolean).join(" · ");
}

const subtotalOf = (lines: Line[]) => lines.reduce((sum, l) => sum + unitPrice(l) * l.quantity, 0);

const countOf = (lines: Line[]) => lines.reduce((sum, l) => sum + l.quantity, 0);

const deliveryFee = (subtotal: number) => (subtotal >= FREE_FROM ? 0 : DELIVERY_FEE);

const pieces = (n: number) => `${n} ${n === 1 ? "piece" : "pieces"}`;

/** Prices are kept in cents and formatted once, at the edge, for the reader's locale. */
function usePrice() {
  const locale = useLocale() ?? "en-IE";
  return React.useMemo(() => {
    const format = new Intl.NumberFormat(locale, { style: "currency", currency: CURRENCY });
    return (cents: number) => format.format(Number(fromMinorUnits(cents, CURRENCY)));
  }, [locale]);
}

/** An amount that changes as the visitor shops: its changed digits roll to the new value. */
function Amount({ cents }: { cents: number }) {
  const locale = useLocale() ?? "en-IE";
  return (
    <NumberRoll
      value={Number(fromMinorUnits(cents, CURRENCY))}
      locale={locale}
      format={{ style: "currency", currency: CURRENCY }}
    />
  );
}

/** "3 pieces", the count rolling. */
function Pieces({ n }: { n: number }) {
  return (
    <>
      <NumberRoll value={n} /> {n === 1 ? "piece" : "pieces"}
    </>
  );
}

/** The cart a visitor starts with in this demo, so the cart and checkout have something in them. */
const sampleCart: Line[] = [
  { key: lineKey("bowl", "Ash", "17"), productId: "bowl", glaze: "Ash", size: "17", quantity: 1 },
  { key: lineKey("cup", "Celadon"), productId: "cup", glaze: "Celadon", quantity: 1 },
];

// ── Studio pictures ──────────────────────────────────────────────────────────

/*
 * Stand-ins for product photography, drawn as SVG and used as ordinary image URLs: the piece in
 * its glaze on a seamless paper backdrop, lit from the left, with a soft contact shadow and a
 * little grain. Like photos, they look the same in the light and the dark theme. A real shop
 * replaces `photo()` with its photo URLs: same ratio (4:5), same light, same angle per view.
 */

type View = "front" | "above" | "detail";

const views: { view: View; label: string }[] = [
  { view: "front", label: "from the front" },
  { view: "above", label: "from above" },
  { view: "detail", label: "close up on the glaze" },
];

function mix(a: string, b: string, t: number) {
  const n = (hex: string, i: number) => parseInt(hex.slice(1 + i * 2, 3 + i * 2), 16);
  const c = [0, 1, 2].map((i) => Math.round(n(a, i) + (n(b, i) - n(a, i)) * t));
  return `#${c.map((v) => v.toString(16).padStart(2, "0")).join("")}`;
}

const ellipse = (cx: number, cy: number, rx: number, ry: number) =>
  `M${cx - rx} ${cy}A${rx} ${ry} 0 1 0 ${cx + rx} ${cy}A${rx} ${ry} 0 1 0 ${cx - rx} ${cy}Z`;

interface Form {
  /** The body's silhouette below the rim. */
  body: string;
  /** The opening: cx, cy, rx, ry. */
  rim: [number, number, number, number];
  /** Where a dipped glaze stops, as a y; without it the body is glazed to the foot. */
  dip?: number;
  foot?: string;
  handle?: string;
  spout?: string;
  /** Half the width of the contact shadow, and its y. */
  shadow: [number, number];
  /** From above: the outer radius and the opening's. */
  above: [number, number];
  /** The point the close-up centres on. */
  focus: [number, number];
  /** How much larger than drawn the piece sits in the frame. */
  scale: number;
}

const forms: Record<Shape, Form> = {
  bowl: {
    body: "M78 262A122 26 0 0 0 322 262C314 334 262 366 200 366C138 366 86 334 78 262Z",
    rim: [200, 262, 122, 26],
    dip: 330,
    foot: "M164 360L168 378H232L236 360Z",
    shadow: [92, 380],
    above: [150, 128],
    focus: [118, 318],
    scale: 1.22,
  },
  cup: {
    body: "M136 222A64 14 0 0 0 264 222C264 294 254 352 230 368H170C146 352 136 294 136 222Z",
    rim: [200, 222, 64, 14],
    foot: "M172 366L174 378H226L228 366Z",
    shadow: [64, 380],
    above: [92, 82],
    focus: [146, 268],
    scale: 1.38,
  },
  vase: {
    body: "M184 150A16 5 0 0 0 216 150C216 196 222 224 242 256C272 300 268 344 246 372H154C132 344 128 300 158 256C178 224 184 196 184 150Z",
    rim: [200, 150, 16, 5],
    shadow: [72, 378],
    above: [104, 22],
    focus: [170, 250],
    scale: 1.25,
  },
  plate: {
    body: ellipse(200, 344, 164, 40),
    rim: [200, 334, 164, 38],
    shadow: [150, 362],
    above: [176, 116],
    focus: [96, 330],
    scale: 1.1,
  },
  jug: {
    body: "M148 196A52 12 0 0 0 252 196C258 250 280 302 270 344C264 364 242 372 200 372C158 372 136 364 130 344C120 302 142 250 148 196Z",
    rim: [200, 196, 52, 12],
    spout: "M166 192C154 190 142 186 131 179C134 190 144 200 160 205Z",
    handle: "M254 226C312 226 318 310 264 326",
    shadow: [92, 380],
    above: [112, 96],
    focus: [148, 228],
    scale: 1.25,
  },
  mug: {
    body: "M140 214A60 13 0 0 0 260 214V354C260 364 236 370 200 370C164 370 140 364 140 354Z",
    rim: [200, 214, 60, 13],
    handle: "M260 246C310 246 310 322 260 322",
    shadow: [80, 380],
    above: [96, 86],
    focus: [160, 260],
    scale: 1.32,
  },
};

const frameGround = "bg-[#e8e6e2]";

/** Photos keep their own light; in the dark theme they step down a little, so they don't glare. */
const photoTone = "dark:brightness-[.86]";

function scene(product: Product, glaze: string, view: View) {
  const tone = glazes[glaze] ?? "#b9b5ae";
  const clay = product.clay === "Porcelain" ? "#ecebe6" : "#cbbba6";
  const f = forms[product.shape];
  const light = mix(tone, "#ffffff", 0.45);
  const dark = mix(tone, "#000000", 0.38);
  const inside = mix(tone, "#000000", 0.28);
  const defs = `
    <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="${paper.top}"/><stop offset=".6" stop-color="${paper.horizon}"/>
      <stop offset="1" stop-color="${paper.floor}"/>
    </linearGradient>
    <radialGradient id="glow" cx=".42" cy=".4" r=".62">
      <stop offset="0" stop-color="#fff" stop-opacity=".6"/><stop offset="1" stop-color="#fff" stop-opacity="0"/>
    </radialGradient>
    <linearGradient id="glaze" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0" stop-color="${light}"/><stop offset=".38" stop-color="${tone}"/>
      <stop offset="1" stop-color="${dark}"/>
    </linearGradient>
    <linearGradient id="clay" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0" stop-color="${mix(clay, "#ffffff", 0.35)}"/><stop offset=".4" stop-color="${clay}"/>
      <stop offset="1" stop-color="${mix(clay, "#000000", 0.32)}"/>
    </linearGradient>
    <linearGradient id="inside" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="${inside}"/><stop offset="1" stop-color="${mix(tone, "#ffffff", 0.2)}"/>
    </linearGradient>
    <radialGradient id="top" cx=".38" cy=".35" r=".75">
      <stop offset="0" stop-color="${light}"/><stop offset=".6" stop-color="${tone}"/>
      <stop offset="1" stop-color="${dark}"/>
    </radialGradient>
    <filter id="soft" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="9"/></filter>
    <filter id="grain"><feTurbulence type="fractalNoise" baseFrequency=".85" numOctaves="2" stitchTiles="stitch"/>
      <feColorMatrix type="saturate" values="0"/></filter>
    <clipPath id="form"><path d="${f.body}"/></clipPath>`;

  let piece: string;
  if (view === "above") {
    const [outer, opening] = f.above;
    const handle = f.handle
      ? `<rect x="${200 + outer - 6}" y="237" width="${Math.round(outer * 0.42)}" height="22" rx="11" fill="${tone}"/>`
      : "";
    const well =
      product.shape === "plate"
        ? `<circle cx="200" cy="248" r="${opening * 0.5}" fill="none" stroke="${dark}" stroke-opacity=".15" stroke-width="1.5"/>`
        : "";
    piece = `
      <circle cx="214" cy="262" r="${outer + 6}" fill="#000" opacity=".16" filter="url(#soft)"/>
      ${handle}
      <circle cx="200" cy="248" r="${outer}" fill="url(#top)"/>
      <circle cx="200" cy="248" r="${opening}" fill="url(#inside)"/>
      <circle cx="200" cy="248" r="${opening}" fill="none" stroke="${light}" stroke-opacity=".7" stroke-width="2"/>
      ${well}`;
  } else {
    const [cx, cy, rx, ry] = f.rim;
    const d = f.dip;
    const glazed =
      d === undefined
        ? `<path d="${f.body}" fill="url(#glaze)"/>`
        : `<path d="${f.body}" fill="url(#clay)"/>
           <g clip-path="url(#form)"><path d="M0 0H400V${d}C360 ${d + 4} 330 ${d - 6} 300 ${d + 2}S240 ${d + 12} 210 ${d + 4}S150 ${d - 4} 120 ${d + 6}S60 ${d} 0 ${d + 2}Z" fill="url(#glaze)"/></g>`;
    const opening =
      product.shape === "plate"
        ? `<path d="${ellipse(cx, cy, rx, ry)}" fill="url(#top)"/>
           <path d="${ellipse(cx, cy + 4, rx * 0.62, ry * 0.58)}" fill="${mix(tone, "#000000", 0.08)}" opacity=".6"/>`
        : `<path d="${ellipse(cx, cy, rx, ry)}" fill="${light}"/>
           <path d="${ellipse(cx, cy + 1, rx - Math.max(3, rx * 0.06), ry - Math.max(1.5, ry * 0.12))}" fill="url(#inside)"/>`;
    const handle = f.handle
      ? `<path d="${f.handle}" fill="none" stroke="${dark}" stroke-width="15" stroke-linecap="round"/>
         <path d="${f.handle}" fill="none" stroke="${tone}" stroke-width="10" stroke-linecap="round"/>`
      : "";
    const shine =
      product.shape === "plate"
        ? ""
        : `<path d="M${cx - rx * 0.72} ${cy + ry + 14}C${cx - rx * 0.8} ${cy + ry + 60} ${cx - rx * 0.7} ${cy + ry + 90} ${cx - rx * 0.56} ${cy + ry + 110}" fill="none" stroke="#fff" stroke-opacity=".35" stroke-width="6" stroke-linecap="round" clip-path="url(#form)"/>`;
    piece = `
      <ellipse cx="208" cy="${f.shadow[1]}" rx="${f.shadow[0]}" ry="12" fill="#000" opacity=".22" filter="url(#soft)"/>
      ${f.foot ? `<path d="${f.foot}" fill="url(#clay)"/>` : ""}
      ${handle}
      ${glazed}
      ${shine}
      ${f.spout ? `<path d="${f.spout}" fill="${tone}"/>` : ""}
      ${opening}`;
  }
  const [fx, fy] = f.focus;
  const framed =
    view === "detail"
      ? `<g transform="translate(200 250) scale(2.6) translate(${-fx} ${-fy})">${piece}</g>`
      : view === "above"
        ? `<g transform="translate(200 250) scale(${Math.min(f.scale, 170 / f.above[0])}) translate(-200 -250)">${piece}</g>`
        : `<g transform="translate(200 290) scale(${f.scale}) translate(-200 -290)">${piece}</g>`;
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 500" width="800" height="1000"><defs>${defs}</defs>
    <rect width="400" height="500" fill="url(#bg)"/><rect width="400" height="500" fill="url(#glow)"/>
    ${framed}
    <rect width="400" height="500" filter="url(#grain)" opacity=".07"/></svg>`;
}

const photoCache = new Map<string, string>();

/** A studio picture's URL. With real photos: `product.photos[glaze][view]`. */
function photo(product: Product, glaze: string, view: View = "front") {
  const key = `${product.id}:${glaze}:${view}`;
  let url = photoCache.get(key);
  if (!url) {
    url = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(scene(product, glaze, view).replace(/\s+/g, " "))}`;
    photoCache.set(key, url);
  }
  return url;
}

const viewLabel = (view: View) => views.find((v) => v.view === view)!.label;

/** A small round sample of a glaze: colour that names a choice, always beside its name. */
function Swatch({ glaze, className = "size-3" }: { glaze: string; className?: string }) {
  return (
    <span
      aria-hidden
      className={`inline-block shrink-0 rounded-full border border-black/15 dark:border-white/25 ${className}`}
      style={{ background: glazes[glaze] }}
    />
  );
}

// ── Shop state ────────────────────────────────────────────────────────────────

type Page = { name: "products" } | { name: "product"; id: string; opened?: boolean } | { name: "checkout" };

function useCart(initial: Line[]) {
  const [lines, setLines] = React.useState<Line[]>(initial);
  const add = React.useCallback((line: Omit<Line, "key">) => {
    const key = lineKey(line.productId, line.glaze, line.size);
    setLines((all) =>
      all.some((l) => l.key === key)
        ? all.map((l) => (l.key === key ? { ...l, quantity: Math.min(10, l.quantity + line.quantity) } : l))
        : [...all, { ...line, key }],
    );
  }, []);
  const setQuantity = React.useCallback(
    (key: string, quantity: number) =>
      setLines((all) => all.map((l) => (l.key === key ? { ...l, quantity } : l))),
    [],
  );
  const remove = React.useCallback((key: string) => setLines((all) => all.filter((l) => l.key !== key)), []);
  const clear = React.useCallback(() => setLines([]), []);
  return { lines, add, setQuantity, remove, clear };
}

type Cart = ReturnType<typeof useCart>;

/** A breadcrumb step that is a button: the demo has no routes. With routes, give it an `href`. */
const crumb = (onClick: () => void) => (
  <button type="button" onClick={onClick} className="cursor-pointer border-0 bg-transparent p-0" />
);

// ── The shop's bar ───────────────────────────────────────────────────────────

/** The terms line, the shop's name and the cart button, whose name says what is in it. */
function ShopBar({
  count,
  onHome,
  onOpenCart,
}: {
  count: number;
  onHome: () => void;
  onOpenCart: () => void;
}) {
  const price = usePrice();
  return (
    <header className="flex flex-col">
      <p className="m-0 flex flex-wrap items-center justify-center gap-x-3 gap-y-1 border-b border-border/60 pb-3 text-center font-mono text-[11px] tracking-[0.08em] text-muted-foreground uppercase">
        <span className="text-foreground-soft">Sample shop</span>
        <span aria-hidden>·</span>
        <span>Free delivery from {price(FREE_FROM)}</span>
        <span aria-hidden className="hidden @md/shop:inline">
          ·
        </span>
        <span className="hidden @md/shop:inline">Pickup at the studio</span>
      </p>
      <div className="flex items-center justify-between gap-4 py-5">
        <button
          type="button"
          onClick={onHome}
          aria-label="Studio Lehm, all pieces"
          className="cursor-pointer rounded-item border-0 bg-transparent p-0 text-start text-foreground focus-ring"
        >
          <Wordmark>Studio Lehm</Wordmark>
        </button>
        {/* Named by what it shows, and the words it can't: "Cart 2 pieces", "Cart empty". */}
        <Button variant="secondary" size="sm" onClick={onOpenCart}>
          <ShoppingBagIcon />
          Cart
          {count > 0 && (
            <Mono className="min-w-3 text-center tabular-nums">
              <NumberRoll value={count} />
            </Mono>
          )}
          <span className="sr-only">{count ? (count === 1 ? "piece" : "pieces") : "empty"}</span>
        </Button>
      </div>
    </header>
  );
}

// ── Product grid ─────────────────────────────────────────────────────────────

/**
 * A product in the grid. Not a box: the picture is the object, in a 20px frame, with the name in
 * Licht and the price in mono under it. The name is the one action, stretched over the whole
 * item, so the picture opens the product too, and the item shows the focus ring (within three
 * levels of the button, where forced colours look for it). A second view shows on hover.
 */
function ProductTile({ product, onOpen }: { product: Product; onOpen: () => void }) {
  const price = usePrice();
  const glaze = product.glazes[0]!;
  return (
    <li className="group relative flex min-w-0 flex-col rounded-card outline-offset-[6px] has-[button:focus-visible]:outline-2 has-[button:focus-visible]:outline-(--control-focus)">
      <AspectRatio
        ratio={4 / 5}
        className={`mb-3.5 overflow-hidden rounded-card border border-border/60 ${frameGround}`}
      >
        <img
          src={photo(product, glaze, "front")}
          alt=""
          width={400}
          height={500}
          decoding="async"
          className={`size-full object-cover ${photoTone}`}
        />
        <img
          src={photo(product, glaze, "above")}
          alt=""
          width={400}
          height={500}
          loading="lazy"
          decoding="async"
          className={`absolute inset-0 size-full object-cover opacity-0 ${photoTone} transition-opacity duration-300 ease-(--ease) motion-reduce:transition-none pointer-fine:group-hover:opacity-100`}
        />
      </AspectRatio>
      {product.tag && (
        // Over a photo, which is light in both themes, the tag keeps the light theme's ink.
        <Tag
          variant={product.tag.variant}
          tone={product.tag.tone}
          className="theme-light absolute start-3 top-3"
        >
          {product.tag.label}
        </Tag>
      )}
      <div className="flex flex-col gap-1 @2xl/shop:flex-row @2xl/shop:items-baseline @2xl/shop:justify-between @2xl/shop:gap-3">
        <h3 className="m-0 font-heading text-[19px] leading-tight font-light tracking-[-0.01em] @3xl/shop:text-[22px]">
          <button
            type="button"
            onClick={onOpen}
            className="cursor-pointer border-0 bg-transparent p-0 text-start text-foreground outline-none after:absolute after:inset-0 after:content-['']"
          >
            {product.name}
          </button>
        </h3>
        <p className="m-0 font-mono text-[13px] text-foreground tabular-nums">
          {product.sizes ? <span className="text-muted-foreground">from </span> : null}
          {price(product.price)}
        </p>
      </div>
      <p className="m-0 mt-1.5 text-[13px] leading-snug text-muted-foreground">{product.line}</p>
      <p className="m-0 mt-2.5 flex items-center gap-1.5">
        {product.glazes.map((g) => (
          <Swatch key={g} glaze={g} className="size-2.5" />
        ))}
        <span className="ms-1 font-mono text-[11px] text-muted-foreground">
          <span className="sr-only">Glazes: {product.glazes.join(", ")}</span>
          <span aria-hidden>{product.glazes.length} glazes</span>
        </span>
      </p>
    </li>
  );
}

function ProductGrid({ onOpen }: { onOpen: (id: string) => void }) {
  const titleId = React.useId();
  const [category, setCategory] = React.useState<Category | "all">("all");
  const shown = category === "all" ? products : products.filter((p) => p.category === category);
  return (
    <section aria-labelledby={titleId} className="flex flex-col gap-10 @3xl/shop:gap-14">
      <div className="grid gap-5 pt-4 @3xl/shop:grid-cols-[minmax(0,7fr)_minmax(0,5fr)] @3xl/shop:items-end @3xl/shop:gap-12 @3xl/shop:pt-10">
        <div className="flex flex-col gap-4">
          <Eyebrow>Tableware</Eyebrow>
          <TwoTone id={titleId}>
            <>Pieces for every day.</>
            <>Thrown and glazed by hand.</>
          </TwoTone>
        </div>
        <Text tone="soft" className="max-w-md @3xl/shop:pb-1.5">
          Made in small batches at the studio. Every glaze runs a little differently, so no two pieces are
          quite alike.
        </Text>
      </div>

      <div className="flex flex-col gap-8">
        <div className="flex flex-wrap items-center justify-between gap-4 border-t border-border/60 pt-5">
          <ToggleGroup
            aria-label="Category"
            value={[category]}
            onValueChange={(v) => v[0] && setCategory(v[0] as Category | "all")}
          >
            {categories.map((c) => (
              <ToggleGroupItem key={c.value} value={c.value}>
                {c.label}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
          <p
            aria-live="polite"
            aria-atomic
            className="m-0 font-mono text-xs text-muted-foreground tabular-nums"
          >
            <Pieces n={shown.length} />
          </p>
        </div>
        <ul
          aria-label="Pieces"
          className="m-0 grid list-none grid-cols-2 gap-x-4 gap-y-10 p-0 @3xl/shop:grid-cols-3 @3xl/shop:gap-x-6 @3xl/shop:gap-y-14"
        >
          {shown.map((product) => (
            <ProductTile key={product.id} product={product} onOpen={() => onOpen(product.id)} />
          ))}
        </ul>
      </div>
      <p className="m-0 border-t border-border/60 pt-5 font-mono text-xs text-muted-foreground">
        Sample shop: pieces, prices and terms are examples, and drawn studio pictures stand in for photos.
      </p>
    </section>
  );
}

// ── Product page ─────────────────────────────────────────────────────────────

/**
 * The pictures: the large one opens the Lightbox, the thumbnails pick which one is large. They
 * follow the chosen glaze.
 */
function Gallery({ product, glaze }: { product: Product; glaze: string }) {
  const [current, setCurrent] = React.useState(0);
  const items = views.map(({ view }) => ({
    src: photo(product, glaze, view),
    alt: `${product.name} in ${glaze}, ${viewLabel(view)}`,
    caption: `${product.name}, ${glaze} — ${viewLabel(view)}`,
  }));
  const shown = items[current]!;
  return (
    <Lightbox items={items} index={current} onIndexChange={setCurrent}>
      <div className="flex min-w-0 flex-col gap-3 @3xl/shop:sticky @3xl/shop:top-6 @3xl/shop:flex-row-reverse @3xl/shop:items-start @3xl/shop:self-start">
        <LightboxTrigger
          index={current}
          className={`group/main relative block w-full min-w-0 flex-1 overflow-hidden rounded-card border border-border/60 ${frameGround} p-0`}
        >
          <AspectRatio ratio={4 / 5}>
            <img
              src={shown.src}
              alt={shown.alt}
              width={400}
              height={500}
              className={`size-full object-cover ${photoTone}`}
            />
          </AspectRatio>
          <span
            aria-hidden
            className="absolute end-3 bottom-3 flex size-8 items-center justify-center rounded-full bg-white/75 text-neutral-700 opacity-80 transition-opacity duration-150 group-hover/main:opacity-100"
          >
            <MaximizeIcon className="size-3.5" />
          </span>
        </LightboxTrigger>
        <ul aria-label="Pictures" className="m-0 flex list-none gap-2 p-0 @3xl/shop:flex-col">
          {items.map((item, i) => (
            <li key={item.src} className="w-14 @3xl/shop:w-16">
              <button
                type="button"
                aria-label={`Show ${views[i]!.label}`}
                aria-pressed={i === current}
                onClick={() => setCurrent(i)}
                className={`block w-full cursor-pointer overflow-hidden rounded-item border border-border/60 ${frameGround} p-0 opacity-60 focus-ring transition-opacity duration-150 hover:opacity-100 aria-pressed:border-foreground aria-pressed:opacity-100`}
              >
                <AspectRatio ratio={4 / 5}>
                  <img
                    src={item.src}
                    alt=""
                    width={64}
                    height={80}
                    className={`size-full object-cover ${photoTone}`}
                  />
                </AspectRatio>
              </button>
            </li>
          ))}
        </ul>
      </div>
    </Lightbox>
  );
}

/** A label over a picker, with the current choice beside it in mono. */
function PickerLabel({ id, label, value }: { id: string; label: string; value: string }) {
  return (
    <div className="flex items-baseline justify-between gap-3">
      <Label id={id} render={<span />}>
        {label}
      </Label>
      <span aria-hidden className="font-mono text-xs text-muted-foreground">
        {value}
      </span>
    </div>
  );
}

function ProductDetail({
  product,
  onBack,
  onAdd,
  onOpenCart,
  moveFocus = false,
}: {
  product: Product;
  /** Move focus here on mount: when someone opened the product from the grid. */
  moveFocus?: boolean;
  onBack: () => void;
  onAdd: (line: Omit<Line, "key">) => void;
  onOpenCart: () => void;
}) {
  const price = usePrice();
  const glazeLabel = React.useId();
  const sizeLabel = React.useId();
  const [glaze, setGlaze] = React.useState(product.glazes[0]!);
  const [size, setSize] = React.useState(product.sizes?.[0]?.value);
  const [quantity, setQuantity] = React.useState(1);
  const [added, setAdded] = React.useState<string | null>(null);
  const each = unitPrice({ productId: product.id, size });
  const sectionRef = React.useRef<HTMLElement>(null);
  const titleId = React.useId();
  const sizeName = product.sizes?.find((s) => s.value === size)?.label;
  const category = categories.find((c) => c.value === product.category)!.label;

  // Arriving from the grid, focus moves to the product so a screen reader starts at its name.
  React.useEffect(() => {
    if (moveFocus) sectionRef.current?.focus({ preventScroll: true });
  }, [moveFocus]);

  function add() {
    onAdd({ productId: product.id, glaze, size, quantity });
    setAdded(`Added ${quantity} × ${product.name}, ${variantLabel({ productId: product.id, glaze, size })}.`);
  }

  return (
    <section
      ref={sectionRef}
      tabIndex={-1}
      aria-labelledby={titleId}
      className="flex flex-col gap-6 pt-2 outline-none"
    >
      <Breadcrumb
        items={[{ label: "All pieces", render: crumb(onBack) }, { label: category }, { label: product.name }]}
      />
      <div className="grid gap-8 @3xl/shop:grid-cols-[minmax(0,7fr)_minmax(0,5fr)] @3xl/shop:gap-14">
        <Gallery key={glaze} product={product} glaze={glaze} />

        <div className="flex min-w-0 flex-col gap-8">
          <div className="flex flex-col gap-3">
            <div className="flex items-center gap-3">
              <Mono className="text-xs text-muted-foreground">{product.sku}</Mono>
              {product.tag && (
                <Tag variant={product.tag.variant} tone={product.tag.tone}>
                  {product.tag.label}
                </Tag>
              )}
            </div>
            <Heading level={2} id={titleId}>
              {product.name}
            </Heading>
            <p className="m-0 text-sm text-muted-foreground">{product.line}</p>
            <p className="m-0 pt-2 font-mono text-[20px] leading-none tabular-nums">
              <Amount cents={each} />
            </p>
          </div>
          <Text tone="soft" size="sm">
            {product.about}
          </Text>

          <div className="flex flex-col gap-6 border-t border-border/60 pt-6">
            <div className="flex flex-col gap-2.5">
              <PickerLabel id={glazeLabel} label="Glaze" value={glaze} />
              <ToggleGroup
                aria-labelledby={glazeLabel}
                value={[glaze]}
                onValueChange={(v) => v[0] && setGlaze(v[0])}
                className="self-start"
              >
                {product.glazes.map((g) => (
                  <ToggleGroupItem key={g} value={g}>
                    <Swatch glaze={g} />
                    {g}
                  </ToggleGroupItem>
                ))}
              </ToggleGroup>
            </div>
            {product.sizes && (
              <div className="flex flex-col gap-2.5">
                <PickerLabel id={sizeLabel} label="Size" value={sizeName ?? ""} />
                <ToggleGroup
                  aria-labelledby={sizeLabel}
                  value={size ? [size] : []}
                  onValueChange={(v) => v[0] && setSize(v[0])}
                  className="self-start"
                >
                  {product.sizes.map((s) => (
                    <ToggleGroupItem key={s.value} value={s.value}>
                      {s.label}
                      {s.extra ? (
                        <span className="font-mono text-[11px] text-muted-foreground">+{price(s.extra)}</span>
                      ) : null}
                    </ToggleGroupItem>
                  ))}
                </ToggleGroup>
              </div>
            )}
            <Field name="quantity" className="self-start">
              <FieldLabel>Quantity</FieldLabel>
              <NumberField
                value={quantity}
                onValueChange={(v) => setQuantity(v ?? 1)}
                min={1}
                max={10}
                className="w-36"
              />
            </Field>
            {/* The one primary in this view. */}
            <Button size="lg" onClick={add}>
              Add to cart ·{" "}
              <span className="font-mono tabular-nums">
                <Amount cents={each * quantity} />
              </span>
            </Button>
            <div aria-live="polite" className="-mt-2 empty:hidden">
              {added && (
                <p className="m-0 flex flex-wrap items-center gap-x-2 gap-y-2 text-sm text-foreground-soft">
                  <CircleCheckIcon aria-hidden className="size-4 text-success" />
                  {added}
                  <Button variant="link" onClick={onOpenCart}>
                    View cart
                  </Button>
                </p>
              )}
            </div>
            <ul className="m-0 flex list-none flex-col gap-2.5 p-0 text-[13px] text-foreground-soft">
              <li className="flex gap-3">
                <TruckIcon aria-hidden className="mt-0.5 size-4 shrink-0 text-muted-foreground" />
                <span>
                  Delivery in 3–5 working days, <Mono className="tabular-nums">{price(DELIVERY_FEE)}</Mono>;
                  free from <Mono className="tabular-nums">{price(FREE_FROM)}</Mono>
                </span>
              </li>
              <li className="flex gap-3">
                <StoreIcon aria-hidden className="mt-0.5 size-4 shrink-0 text-muted-foreground" />
                <span>Pickup at the studio, Thursday to Saturday, free</span>
              </li>
              <li className="flex gap-3">
                <RotateCcwIcon aria-hidden className="mt-0.5 size-4 shrink-0 text-muted-foreground" />
                <span>Returns within 30 days, unused</span>
              </li>
            </ul>
          </div>

          <Accordion defaultValue={["details"]}>
            <AccordionItem value="details">
              <AccordionTrigger>Details</AccordionTrigger>
              <AccordionPanel>
                <dl className="m-0 grid grid-cols-[minmax(0,6rem)_minmax(0,1fr)] gap-x-4 gap-y-2.5 text-sm">
                  {(
                    [
                      ["Clay", product.clay],
                      ["Glaze", glaze],
                      ["Size", sizeName ?? product.measure ?? "One size"],
                      ["Made", "Thrown and glazed at the studio"],
                      ["Code", product.sku],
                    ] as const
                  ).map(([term, detail]) => (
                    <React.Fragment key={term}>
                      <dt className="pt-0.5 eyebrow">{term}</dt>
                      <dd className="m-0 text-foreground-soft">{detail}</dd>
                    </React.Fragment>
                  ))}
                </dl>
              </AccordionPanel>
            </AccordionItem>
            <AccordionItem value="care">
              <AccordionTrigger>Care</AccordionTrigger>
              <AccordionPanel>{product.care}</AccordionPanel>
            </AccordionItem>
            <AccordionItem value="terms">
              <AccordionTrigger>Delivery and returns</AccordionTrigger>
              <AccordionPanel>
                Delivery costs {price(DELIVERY_FEE)} and is free from {price(FREE_FROM)}; pickup at the studio
                is free. Return unused pieces within 30 days. Sample terms: set your own.
              </AccordionPanel>
            </AccordionItem>
          </Accordion>
        </div>
      </div>
    </section>
  );
}

// ── Cart ─────────────────────────────────────────────────────────────────────

/** The figures under the lines: a description list, the amounts in mono, the total last. */
function Totals({
  rows,
}: {
  rows: { term: string; amount: React.ReactNode; note?: string; total?: boolean }[];
}) {
  return (
    <dl className="m-0 flex flex-col">
      {rows.map((row) => (
        <div
          key={row.term}
          className={`flex items-baseline justify-between gap-4 py-1.5 ${row.total ? "mt-2 border-t border-border/60 pt-4" : ""}`}
        >
          <dt className={row.total ? "text-[15px] font-medium" : "text-sm text-foreground-soft"}>
            {row.term}
            {row.note && <span className="block text-xs text-muted-foreground">{row.note}</span>}
          </dt>
          <dd className={`m-0 shrink-0 font-mono tabular-nums ${row.total ? "text-[20px]" : "text-sm"}`}>
            {row.amount}
          </dd>
        </div>
      ))}
    </dl>
  );
}

/** A line's picture: the studio picture in the line's glaze, small, at the same ratio. */
function Thumb({ line, className }: { line: Line; className: string }) {
  const product = productById(line.productId);
  return (
    <span
      className={`block shrink-0 overflow-hidden rounded-item border border-border/60 ${frameGround} ${className}`}
    >
      <AspectRatio ratio={4 / 5}>
        <img
          src={photo(product, line.glaze)}
          alt=""
          width={72}
          height={90}
          className={`size-full object-cover ${photoTone}`}
        />
      </AspectRatio>
    </span>
  );
}

/** The cart's lines: picture, name and choices, the line's price, quantity and remove. */
function CartLines({ cart }: { cart: Cart }) {
  const price = usePrice();
  return (
    <ul aria-label="Pieces in your cart" className="m-0 flex list-none flex-col p-0">
      {cart.lines.map((line) => {
        const product = productById(line.productId);
        return (
          <li key={line.key} className="flex gap-4 border-b border-border/60 py-5 first:pt-1">
            <Thumb line={line} className="w-[72px]" />
            <div className="flex min-w-0 flex-1 flex-col justify-between gap-3">
              <div className="flex items-start justify-between gap-3">
                <div className="flex min-w-0 flex-col gap-1">
                  <p className="m-0 text-[15px] leading-snug font-medium">{product.name}</p>
                  <p className="m-0 flex items-center gap-1.5 text-[13px] text-muted-foreground">
                    <Swatch glaze={line.glaze} className="size-2.5" />
                    {variantLabel(line)}
                  </p>
                </div>
                <p className="m-0 text-end font-mono text-sm tabular-nums">
                  {line.quantity > 1 && (
                    <span className="block text-[11px] text-muted-foreground">
                      <NumberRoll value={line.quantity} /> × {price(unitPrice(line))}
                    </span>
                  )}
                  <Amount cents={unitPrice(line) * line.quantity} />
                </p>
              </div>
              <div className="flex items-center justify-between gap-3">
                <NumberField
                  size="sm"
                  aria-label={`Quantity of ${product.name}`}
                  value={line.quantity}
                  onValueChange={(v) => cart.setQuantity(line.key, v ?? 1)}
                  min={1}
                  max={10}
                  className="w-28"
                />
                <Button
                  size="sm"
                  variant="ghost"
                  aria-label={`Remove ${product.name}, ${variantLabel(line)}`}
                  onClick={() => cart.remove(line.key)}
                >
                  Remove
                </Button>
              </div>
            </div>
          </li>
        );
      })}
    </ul>
  );
}

/** How far the cart is from free delivery, as a quiet track that fills. */
function FreeDelivery({ subtotal }: { subtotal: number }) {
  const price = usePrice();
  const toGo = FREE_FROM - subtotal;
  return (
    <Progress
      value={Math.min(100, (subtotal / FREE_FROM) * 100)}
      tone={toGo > 0 ? "default" : "success"}
      label={
        toGo > 0 ? (
          <>
            <Amount cents={toGo} /> to free delivery
          </>
        ) : (
          "Free delivery on this order"
        )
      }
      getAriaValueText={() =>
        toGo > 0 ? `${price(subtotal)} of ${price(FREE_FROM)} for free delivery` : "Free delivery reached"
      }
    />
  );
}

function CartDrawer({
  cart,
  open,
  onOpenChange,
  onCheckout,
}: {
  cart: Cart;
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onCheckout: () => void;
}) {
  const subtotal = subtotalOf(cart.lines);
  const count = countOf(cart.lines);
  return (
    <Drawer side="right" open={open} onOpenChange={onOpenChange}>
      <DrawerContent>
        <DrawerHeader>
          <DrawerTitle>Your cart</DrawerTitle>
          <DrawerDescription className="text-sm">
            {count ? (
              <>
                <Pieces n={count} />. Delivery or pickup is chosen at checkout.
              </>
            ) : (
              "Nothing in it yet."
            )}
          </DrawerDescription>
        </DrawerHeader>
        {cart.lines.length ? (
          <>
            <FreeDelivery subtotal={subtotal} />
            <CartLines cart={cart} />
            {/* Pinned to the bottom of the panel, so the total and checkout stay in reach of a long cart. */}
            <DrawerFooter className="sticky bottom-0 -mx-6 -mb-6 flex-col gap-4 border-t border-border/60 bg-field-surface px-6 pt-5 pb-6 sm:-mx-8 sm:-mb-8 sm:flex-col sm:items-stretch sm:px-8 sm:pb-8">
              <Totals
                rows={[
                  { term: "Subtotal", amount: <Amount cents={subtotal} /> },
                  {
                    term: "Delivery",
                    amount: <Amount cents={deliveryFee(subtotal)} />,
                    note: deliveryFee(subtotal) ? "Pickup at the studio is free." : undefined,
                  },
                  {
                    term: "Total with delivery",
                    amount: <Amount cents={subtotal + deliveryFee(subtotal)} />,
                    total: true,
                  },
                ]}
              />
              <Button size="lg" onClick={onCheckout}>
                Go to checkout
              </Button>
              <DrawerClose render={<Button variant="ghost" />}>Keep browsing</DrawerClose>
            </DrawerFooter>
          </>
        ) : (
          <Empty>
            <EmptyMedia>
              <ShoppingBagIcon />
            </EmptyMedia>
            <EmptyTitle>Your cart is empty</EmptyTitle>
            <EmptyDescription>Pick a piece and its glaze, and it waits here.</EmptyDescription>
            <EmptyActions>
              <DrawerClose render={<Button variant="secondary" />}>Browse the pieces</DrawerClose>
            </EmptyActions>
          </Empty>
        )}
      </DrawerContent>
    </Drawer>
  );
}

// ── Checkout ─────────────────────────────────────────────────────────────────

/** A pretend round trip that never resolves after unmount. */
function useFakeRequest() {
  const timer = React.useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  React.useEffect(() => () => clearTimeout(timer.current), []);
  return React.useCallback(
    (ms: number) =>
      new Promise<void>((resolve) => {
        clearTimeout(timer.current);
        timer.current = setTimeout(resolve, ms);
      }),
    [],
  );
}

type Method = "delivery" | "pickup";

/** The order: what is in it, and what it costs with the chosen way to get it. */
function OrderSummary({
  lines,
  method,
  onEdit,
  titleId,
}: {
  lines: Line[];
  method: Method;
  onEdit?: () => void;
  titleId: string;
}) {
  const subtotal = subtotalOf(lines);
  const delivery = method === "pickup" ? 0 : deliveryFee(subtotal);
  return (
    <>
      <div className="flex items-baseline justify-between gap-3">
        <h3 id={titleId} className="m-0 eyebrow">
          Your order
        </h3>
        {onEdit ? (
          <Button variant="link" onClick={onEdit}>
            Edit cart
          </Button>
        ) : (
          <Mono className="text-xs text-muted-foreground tabular-nums">
            <Pieces n={countOf(lines)} />
          </Mono>
        )}
      </div>
      <ul className="m-0 flex list-none flex-col gap-4 p-0">
        {lines.map((line) => {
          const product = productById(line.productId);
          return (
            <li key={line.key} className="flex items-center gap-3">
              <Thumb line={line} className="w-12" />
              <span className="flex min-w-0 flex-1 flex-col gap-0.5">
                <span className="text-sm font-medium">{product.name}</span>
                <span className="text-xs text-muted-foreground">
                  {variantLabel(line)} · <NumberRoll value={line.quantity} /> ×
                </span>
              </span>
              <Mono className="text-sm tabular-nums">
                <Amount cents={unitPrice(line) * line.quantity} />
              </Mono>
            </li>
          );
        })}
      </ul>
      <Totals
        rows={[
          { term: "Subtotal", amount: <Amount cents={subtotal} /> },
          {
            term: method === "pickup" ? "Pickup" : "Delivery",
            amount: delivery ? <Amount cents={delivery} /> : "Free",
          },
          { term: "Total", amount: <Amount cents={subtotal + delivery} />, total: true },
        ]}
      />
    </>
  );
}

/** One way to get the order, as a row of the radio group: what it is, when, and what it costs. */
function MethodOption({
  value,
  title,
  detail,
  cost,
}: {
  value: Method;
  title: string;
  detail: string;
  cost: string;
}) {
  return (
    <FieldItem className="w-full self-stretch">
      <FieldLabel className="w-full cursor-pointer items-start gap-3 border-b border-border/60 py-4 font-normal">
        <Radio value={value} className="mt-0.5" />
        <span className="flex min-w-0 flex-1 flex-col gap-0.5">
          <span className="text-[15px] font-medium text-foreground">{title}</span>
          <span className="text-[13px] text-muted-foreground">{detail}</span>
        </span>
        <Mono className="shrink-0 text-sm tabular-nums">{cost}</Mono>
      </FieldLabel>
    </FieldItem>
  );
}

/** The heading of a part of the form: a mono index, then its name in Licht. */
const stepTitle =
  "float-left mb-1 flex w-full items-baseline gap-3 font-heading text-[22px] font-light tracking-[-0.01em] normal-case text-foreground";

function Step({ n, children }: { n: number; children: React.ReactNode }) {
  return (
    <FieldsetLegend className={stepTitle}>
      <Index n={n} aria-hidden />
      {children}
    </FieldsetLegend>
  );
}

function Confirmation({
  name,
  email,
  method,
  lines,
  onDone,
}: {
  name: string;
  email: string;
  method: Method;
  lines: Line[];
  onDone: () => void;
}) {
  const ref = React.useRef<HTMLElement>(null);
  const titleId = React.useId();
  const summaryId = React.useId();
  React.useEffect(() => ref.current?.focus({ preventScroll: true }), []);
  const first = name.trim().split(/\s+/)[0] ?? "";
  const next =
    method === "pickup"
      ? [
          `A confirmation goes to ${email}.`,
          "We pack your pieces and email you when they are ready to collect.",
          "Pick them up at the studio, Thursday to Saturday.",
        ]
      : [
          `A confirmation goes to ${email}.`,
          "We pack your pieces and send them within two working days.",
          "The parcel arrives in 3–5 working days, with a tracking link.",
        ];
  return (
    <section
      ref={ref}
      tabIndex={-1}
      aria-labelledby={titleId}
      className="grid gap-10 pt-4 outline-none @3xl/shop:grid-cols-[minmax(0,7fr)_minmax(0,5fr)] @3xl/shop:gap-14 @3xl/shop:pt-10"
    >
      <div className="flex min-w-0 flex-col items-start gap-6">
        <p className="m-0 flex items-center gap-2 font-mono text-xs tracking-[0.08em] text-success uppercase">
          <CircleCheckIcon aria-hidden className="size-4" />
          Order received
        </p>
        <TwoTone id={titleId}>
          <>{first ? `Thank you, ${first}.` : "Thank you."}</>
          <>We'll start packing.</>
        </TwoTone>
        <p className="m-0 font-mono text-xs text-muted-foreground">
          Sample order: nothing was sent and nothing was charged.
        </p>
        <ol aria-label="What happens next" className="m-0 flex w-full list-none flex-col p-0">
          {next.map((step, i) => (
            <li key={step} className="flex gap-4 border-t border-border/60 py-4 text-foreground-soft">
              <Index n={i + 1} className="pt-1" />
              <span className="min-w-0 wrap-anywhere">{step}</span>
            </li>
          ))}
        </ol>
        <Button variant="secondary" onClick={onDone}>
          Back to the shop
        </Button>
      </div>
      <aside
        aria-labelledby={summaryId}
        className="flex flex-col gap-5 p-5 surface-container @3xl/shop:self-start @3xl/shop:p-6"
      >
        <OrderSummary lines={lines} method={method} titleId={summaryId} />
      </aside>
    </section>
  );
}

function Checkout({ cart, onBack, onEditCart }: { cart: Cart; onBack: () => void; onEditCart: () => void }) {
  const price = usePrice();
  const request = useFakeRequest();
  const [method, setMethod] = React.useState<Method>("delivery");
  const [pending, setPending] = React.useState(false);
  const [placed, setPlaced] = React.useState<{ name: string; email: string; lines: Line[] } | null>(null);
  const subtotal = subtotalOf(cart.lines);
  const fee = deliveryFee(subtotal);
  const total = subtotal + (method === "pickup" ? 0 : fee);
  const titleId = React.useId();
  const summaryId = React.useId();

  async function submit(values: Record<string, unknown>) {
    if (pending) return;
    setPending(true);
    await request(900);
    setPending(false);
    // The order is placed: keep what was in it for the confirmation, and empty the cart.
    setPlaced({ name: String(values.name ?? ""), email: String(values.email ?? ""), lines: cart.lines });
    cart.clear();
  }

  if (placed)
    return (
      <Confirmation
        name={placed.name}
        email={placed.email}
        method={method}
        lines={placed.lines}
        onDone={onBack}
      />
    );

  if (!cart.lines.length)
    return (
      <Empty className="py-16">
        <EmptyMedia>
          <ShoppingBagIcon />
        </EmptyMedia>
        <EmptyTitle>Nothing to check out</EmptyTitle>
        <EmptyDescription>Your cart is empty. Pick a piece and its glaze first.</EmptyDescription>
        <EmptyActions>
          <Button variant="secondary" onClick={onBack}>
            Browse the pieces
          </Button>
        </EmptyActions>
      </Empty>
    );

  return (
    <section aria-labelledby={titleId} className="flex flex-col gap-6 pt-2">
      <Breadcrumb
        items={[
          { label: "Shop", render: crumb(onBack) },
          { label: "Cart", render: crumb(onEditCart) },
          { label: "Checkout" },
        ]}
      />
      <Heading level={2} id={titleId}>
        Checkout
      </Heading>
      <div className="grid gap-10 @3xl/shop:grid-cols-[minmax(0,7fr)_minmax(0,5fr)] @3xl/shop:gap-14">
        {/* First on a phone, so the order is in view before the form; beside it from @3xl. */}
        <aside
          aria-labelledby={summaryId}
          className="flex flex-col gap-5 p-5 surface-container @3xl/shop:sticky @3xl/shop:top-6 @3xl/shop:order-last @3xl/shop:self-start @3xl/shop:p-6"
        >
          <OrderSummary lines={cart.lines} method={method} onEdit={onEditCart} titleId={summaryId} />
        </aside>

        <Form className="@container min-w-0 gap-10" onFormSubmit={submit}>
          <Fieldset className="gap-5">
            <Step n={1}>Contact</Step>
            <div className="grid gap-5 @md/shop:grid-cols-2">
              <Field name="name">
                <FieldLabel>Full name</FieldLabel>
                <Input required autoComplete="name" placeholder="Mira Hofmann" />
                <FieldError match="valueMissing">The name for the parcel or the pickup.</FieldError>
              </Field>
              <Field name="email">
                <FieldLabel>Email</FieldLabel>
                <Input required type="email" autoComplete="email" placeholder="mira@example.com" />
                <FieldError match="valueMissing">We send the confirmation here.</FieldError>
                <FieldError match="typeMismatch">Enter an email address, like mira@example.com.</FieldError>
              </Field>
            </div>
          </Fieldset>

          <Field name="method">
            <Fieldset
              render={<RadioGroup value={method} onValueChange={(v) => setMethod(v as Method)} />}
              className="gap-0"
            >
              <Step n={2}>Delivery or pickup</Step>
              <div className="mt-3 w-full border-t border-border/60">
                <MethodOption
                  value="delivery"
                  title="Delivery"
                  detail="3–5 working days, with a tracking link"
                  cost={fee ? price(fee) : "Free"}
                />
                <MethodOption
                  value="pickup"
                  title="Pickup at the studio"
                  detail="Thursday to Saturday; we email you when it is ready"
                  cost="Free"
                />
              </div>
            </Fieldset>
          </Field>

          {method === "delivery" && (
            <Fieldset className="gap-5">
              <Step n={3}>Delivery address</Step>
              <Field name="street">
                <FieldLabel>Street and number</FieldLabel>
                <Input required autoComplete="street-address" placeholder="Lindenstraße 12" />
                <FieldError match="valueMissing">Where the parcel goes.</FieldError>
              </Field>
              <div className="grid gap-5 @md/shop:grid-cols-[minmax(0,1fr)_minmax(0,2fr)]">
                <Field name="postcode">
                  <FieldLabel>Postcode</FieldLabel>
                  <Input required autoComplete="postal-code" inputMode="numeric" placeholder="10115" />
                  <FieldError match="valueMissing">Add the postcode.</FieldError>
                </Field>
                <Field name="city">
                  <FieldLabel>City</FieldLabel>
                  <Input required autoComplete="address-level2" placeholder="Berlin" />
                  <FieldError match="valueMissing">Add the city.</FieldError>
                </Field>
              </div>
            </Fieldset>
          )}

          <div className="flex flex-col gap-2">
            <h3 className={`m-0 ${stepTitle}`}>
              <Index n={method === "delivery" ? 4 : 3} aria-hidden />
              Payment
            </h3>
            <Text tone="muted" size="sm">
              Sample: in a real shop, payment comes next, on your payment provider's page. Nothing is charged
              here.
            </Text>
          </div>

          {/* On a phone the total and the button stay at the bottom of the screen, over the page
              ground; from @3xl they simply end the form. */}
          <div className="surface-page sticky bottom-0 z-10 -mx-4 flex items-center gap-4 border-t border-border/60 px-4 pt-3 pb-[calc(0.75rem+env(safe-area-inset-bottom,0px))] @3xl/shop:static @3xl/shop:mx-0 @3xl/shop:block @3xl/shop:border-0 @3xl/shop:p-0 @3xl/shop:[background:none] @3xl/shop:before:hidden @3xl/shop:after:hidden">
            <p className="m-0 flex flex-col @3xl/shop:hidden">
              <span className="text-xs text-muted-foreground">Total</span>
              <Mono className="text-[17px] tabular-nums">
                <Amount cents={total} />
              </Mono>
            </p>
            <Button
              type="submit"
              size="lg"
              loading={pending}
              loadingLabel="Placing your order"
              className="flex-1 @3xl/shop:w-full"
            >
              <span>
                Place order ·{" "}
                <span className="font-mono tabular-nums">
                  <Amount cents={total} />
                </span>
              </span>
            </Button>
          </div>
        </Form>
      </div>
    </section>
  );
}

// ── The shop ─────────────────────────────────────────────────────────────────

type ShopView = "products" | "product" | "cart" | "checkout";

function ShopFront({ start }: { start: ShopView }) {
  const cart = useCart(sampleCart);
  const [page, setPage] = React.useState<Page>(
    start === "product"
      ? { name: "product", id: "bowl" }
      : start === "checkout"
        ? { name: "checkout" }
        : { name: "products" },
  );
  const [cartOpen, setCartOpen] = React.useState(start === "cart");
  const count = countOf(cart.lines);
  const home = () => setPage({ name: "products" });

  return (
    <div className="@container/shop flex w-full max-w-5xl flex-col gap-4">
      <ShopBar count={count} onHome={home} onOpenCart={() => setCartOpen(true)} />
      {/* Says what changed in the cart, for people who can't see the count on the button. */}
      <p aria-live="polite" className="sr-only">
        {count ? `Cart: ${pieces(count)}` : "Cart is empty"}
      </p>
      {page.name === "products" && (
        <ProductGrid onOpen={(id) => setPage({ name: "product", id, opened: true })} />
      )}
      {page.name === "product" && (
        <ProductDetail
          key={page.id}
          product={productById(page.id)}
          moveFocus={page.opened}
          onBack={home}
          onAdd={cart.add}
          onOpenCart={() => setCartOpen(true)}
        />
      )}
      {page.name === "checkout" && (
        <Checkout cart={cart} onBack={home} onEditCart={() => setCartOpen(true)} />
      )}
      <CartDrawer
        cart={cart}
        open={cartOpen}
        onOpenChange={setCartOpen}
        onCheckout={() => {
          setCartOpen(false);
          setPage({ name: "checkout" });
        }}
      />
    </div>
  );
}

/** The whole shop: the grid, a product, the cart drawer and checkout. `view` picks where it starts. */
export function Shop({ view = "products" }: { view?: ShopView }) {
  return <ShopFront key={view} start={view} />;
}
```

A fictional ceramics studio, as an editorial shop: a grid of photos with the names in Licht and the prices in mono, a product page with a gallery, a cart drawer and a one-page checkout. All sample content — drawn studio pictures for photos, nothing sent, no payment. The View control opens the demo on a product, the cart or checkout.

## Usage

The grid is not a row of boxes. Each photo is the object, in a 20px frame; the name, price and one line sit on the page under it. Keep prices as integer cents and format once, at the edge, for the reader's locale.

```tsx
import { AspectRatio, Tag, fromMinorUnits, useLocale } from "@zonsh/ui";

function usePrice(currency = "EUR") {
  const locale = useLocale() ?? "en-IE";
  const format = new Intl.NumberFormat(locale, { style: "currency", currency });
  return (cents: number) => format.format(Number(fromMinorUnits(cents, currency)));
}

function ProductTile({ product, onOpen }: { product: Product; onOpen: () => void }) {
  const price = usePrice();
  return (
    // The name is the one action, stretched over the item; the item shows its focus ring.
    <li className="relative flex flex-col gap-3.5 rounded-card outline-offset-[6px] has-[button:focus-visible]:outline-2 has-[button:focus-visible]:outline-(--control-focus)">
      <AspectRatio ratio={4 / 5} className="overflow-hidden rounded-card border border-border/60">
        <img src={product.photo} alt="" width={800} height={1000} className="size-full object-cover" />
      </AspectRatio>
      {product.tag && <Tag className="theme-light absolute start-3 top-3">{product.tag}</Tag>}
      <div className="flex items-baseline justify-between gap-3">
        <h3 className="m-0 font-heading text-[22px] font-light">
          <button type="button" onClick={onOpen} className="text-start after:absolute after:inset-0 after:content-['']">
            {product.name}
          </button>
        </h3>
        <p className="m-0 font-mono text-[13px] tabular-nums">{price(product.price)}</p>
      </div>
      <p className="m-0 text-[13px] text-muted-foreground">{product.line}</p>
    </li>
  );
}

<ul aria-label="Pieces" className="m-0 grid list-none grid-cols-2 gap-x-4 gap-y-10 p-0 @3xl:grid-cols-3 @3xl:gap-x-6 @3xl:gap-y-14">
  {products.map((p) => <ProductTile key={p.id} product={p} onOpen={() => open(p.id)} />)}
</ul>;
```

- `AspectRatio` in a `rounded-card` frame — one ratio for the whole shop, so names and prices line up.
- The name in Licht (`font-heading`, weight 300), the price in Licht Mono with `tabular-nums`.
- `fromMinorUnits` — exact cents to amount, no float rounding.

With routes, make the name a link (``<a href={`/shop/${p.slug}`}>``); the overlay works the same.

To adapt it, replace `products` and `photo()` with your catalogue and photo URLs, keep the delivery terms in one place (`DELIVERY_FEE`, `FREE_FROM`) so the product page, cart and checkout can't disagree, and hand over to your payment provider after "Place order".

### Product photos

- **One ratio** everywhere (4:5 or 1:1), cropped with `object-cover`: grid, gallery, cart lines and the order summary.
- **The product on one plain ground**, the same light and angle for each view (front, from above, a close-up), no baked-in text. A `Tag` says "Few left".
- **Photos keep their own light** in the dark theme: the demo steps them down with `dark:brightness-[.86]` instead of inverting anything, and tags over a photo take `theme-light`.
- **Alt text says what is in it** ("Breakfast bowl in Slate, from above"); `alt=""` in the grid, where the name beside it says it.
- **Lazy-load** below the first row, with `width` and `height`.

The demo draws its pictures as SVG — a piece in its glaze on grey paper, a contact shadow, a little grain — and uses them as ordinary `<img>` URLs, so swapping in photos changes nothing else.

## What it shows

- **The grid**: a terms line ("Sample shop · Free delivery from €80.00"), the shop's `Wordmark` and a secondary cart button with the count; a `TwoTone` headline and one line; a category `ToggleGroup` with a live count; then the photos. Hovering a photo shows the piece from above.
- **The product page**: a `Breadcrumb`; the gallery — a large photo that opens the `Lightbox`, thumbnails that choose it, sticky beside the text from the two-column width; the code in mono, the name in Licht, the price; glaze and size as `ToggleGroup`s, each glaze with its swatch; quantity; "Add to cart" with the price for that quantity; delivery, pickup and returns as three lines with icons; details, care and terms in an `Accordion`.
- **The cart drawer**: a `Progress` track to free delivery, each line with its photo, choices, `NumberField` quantity, Remove and its price, and the totals and "Go to checkout" pinned to the bottom of the panel.
- **Checkout**: one page, numbered parts — contact, delivery or pickup, the address only for delivery, payment as the provider's step — with the order on a square `surface-container` beside it (first, on a phone). On a phone the total and "Place order" stay at the bottom of the screen. "Place order" keeps its width under the spinner; the confirmation replaces the page, says what happens next, keeps the order and empties the cart.

## When to use

- A small shop: up to a few dozen products with a couple of choices each — a studio, a roastery, a bakery.
- A product beside its story: the grid as a section of a marketing page.
- Hundreds of products: add a `FilterBar` and pagination. Plans: the `Pricing` block.
- Payment is your provider's: hand over to its form or redirect after the order step; don't build card fields.

## Examples

### Product page

The gallery follows the chosen glaze; the large photo opens the Lightbox, the thumbnails choose it. Glaze and size are `ToggleGroup`s (a size that costs more says so in mono), quantity a `NumberField`, then "Add to cart" — the one primary, with the price for that quantity. Adding is announced in a polite live region with a link to the cart.

```tsx
import { Accordion, AccordionItem, AccordionPanel, AccordionTrigger, AspectRatio, Breadcrumb, Button, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader, DrawerTitle, Empty, EmptyActions, EmptyDescription, EmptyMedia, EmptyTitle, Eyebrow, Field, FieldError, FieldItem, FieldLabel, Fieldset, FieldsetLegend, Form, Heading, Index, Input, Label, Lightbox, LightboxTrigger, Mono, NumberField, NumberRoll, Progress, Radio, RadioGroup, Tag, Text, ToggleGroup, ToggleGroupItem, TwoTone, fromMinorUnits, useLocale } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { CircleCheckIcon, MaximizeIcon, RotateCcwIcon, ShoppingBagIcon, StoreIcon, TruckIcon } from "lucide-react";
import * as React from "react";

// CURRENCY, DELIVERY_FEE, FREE_FROM, Shape, Category, categories, glazes, Product, products, productById, Line, lineKey, unitPrice, variantLabel, subtotalOf, countOf, deliveryFee, pieces, usePrice, Amount, Pieces, sampleCart, View, views, mix, ellipse, Form, forms, frameGround, photoTone, scene, photoCache, photo, viewLabel, Swatch, Page, useCart, Cart, crumb, ShopBar, ProductTile, ProductGrid, Gallery, PickerLabel, ProductDetail, Totals, Thumb, CartLines, FreeDelivery, CartDrawer, useFakeRequest, Method, OrderSummary, MethodOption, stepTitle, Step, Confirmation, Checkout, ShopView, ShopFront: as in the first example on this page that uses them.

/** The product page on its own: the gallery, glaze and size, quantity and the one primary. */
export function ProductPage() {
  return <ShopFront start="product" />;
}
```

### Checkout

Delivery or pickup as rows of a `RadioGroup` with costs; the address appears only for delivery, and the order beside the form follows the choice. The phone keeps the total and the button in a bar at the bottom.

```tsx
import { Accordion, AccordionItem, AccordionPanel, AccordionTrigger, AspectRatio, Breadcrumb, Button, Drawer, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader, DrawerTitle, Empty, EmptyActions, EmptyDescription, EmptyMedia, EmptyTitle, Eyebrow, Field, FieldError, FieldItem, FieldLabel, Fieldset, FieldsetLegend, Form, Heading, Index, Input, Label, Lightbox, LightboxTrigger, Mono, NumberField, NumberRoll, Progress, Radio, RadioGroup, Tag, Text, ToggleGroup, ToggleGroupItem, TwoTone, fromMinorUnits, useLocale } from "@zonsh/ui";
import { Wordmark } from "@zonsh/ui/brand";
import { CircleCheckIcon, MaximizeIcon, RotateCcwIcon, ShoppingBagIcon, StoreIcon, TruckIcon } from "lucide-react";
import * as React from "react";

// CURRENCY, DELIVERY_FEE, FREE_FROM, Shape, Category, categories, glazes, Product, products, productById, Line, lineKey, unitPrice, variantLabel, subtotalOf, countOf, deliveryFee, pieces, usePrice, Amount, Pieces, sampleCart, View, views, mix, ellipse, Form, forms, frameGround, photoTone, scene, photoCache, photo, viewLabel, Swatch, Page, useCart, Cart, crumb, ShopBar, ProductTile, ProductGrid, Gallery, PickerLabel, ProductDetail, Totals, Thumb, CartLines, FreeDelivery, CartDrawer, useFakeRequest, Method, OrderSummary, MethodOption, stepTitle, Step, Confirmation, Checkout, ShopView, ShopFront: as in the first example on this page that uses them.

/** Checkout on its own: the order beside the form, delivery or pickup, and the address only for delivery. */
export function CheckoutPage() {
  return <ShopFront start="checkout" />;
}
```

## The parts

| Part                                      | Page         | Job                                                                       |
| ----------------------------------------- | ------------ | ------------------------------------------------------------------------- |
| `AspectRatio`                             | Aspect Ratio | Every photo at one ratio: grid, gallery, cart lines, order summary        |
| `Lightbox`, `LightboxTrigger`             | Lightbox     | The product's photos, full screen, from the large one in the gallery      |
| `TwoTone`, `Eyebrow`, `Heading`           | Typography   | The grid's headline; the product's name and the checkout's title in Licht |
| `Breadcrumb`                              | Breadcrumb   | Where the product or checkout sits, with a way back                       |
| `Tag`                                     | Tag          | Stock and making notes: "Few left" (warning), "Made to order"             |
| `ToggleGroup`                             | Toggle Group | Category on the grid; glaze (with swatches) and size on the product       |
| `NumberField`                             | Number Field | The quantity, on the product page and on each cart line                   |
| `Accordion`                               | Accordion    | Details, care, delivery and returns, under the button                     |
| `Drawer`                                  | Drawer       | The cart, from the side, over whatever page the reader is on              |
| `Progress`                                | Progress     | How far the cart is from free delivery                                    |
| `Empty`                                   | Empty        | The empty cart, with a way back to the products                           |
| `Form`, `Field`, `Fieldset`, `RadioGroup` | Form, Field  | Checkout: contact, delivery or pickup, the address only for delivery      |
| `Index`                                   | Typography   | The numbers of the checkout's parts and of the confirmation's next steps  |
| `Button`                                  | Button       | The cart button with its count; "Place order", `loading` while pending    |
| `fromMinorUnits`                          | Money Input  | Cents to the exact amount string, for `Intl.NumberFormat`                 |

## Brand rules

- **Do** keep one primary per view: "Add to cart", "Go to checkout", "Place order". The cart button, the way back and "Keep browsing" are secondary or ghost.
- **Do** set names in Licht, and prices, codes and counts in tabular Licht Mono; compute in minor units, and show delivery costs early.
- **Do** let the photos be the objects. The grid, the terms and the checkout sit under hairlines; the order summary is a square region, not a card.
- **Do** mark sample content as sample.
- **Don't** invent reviews, ratings, sales counts, quotes or "was" prices.
- **Don't** fake scarcity: "Few left" only when true, no countdowns.
- **Don't** colour prices, the count or "Add to cart". Colour names a glaze in its swatch (always beside its name), a low-stock warning and a placed order.
- **Don't** build card-number fields.

## Accessibility

- The grid is a list named "Pieces"; each item's name is a button (or link) stretched over it — one target, one name — and the item shows the focus ring. The category is a named toggle group; the count after it is a polite live region.
- Photos take alt text that says what is in them; in the grid, where the name is beside the photo, `alt=""`. The swatches are hidden; the glaze is read by name.
- The cart button is named with its count ("Cart 3 pieces", "Cart empty"), with the words the badge can't show in `sr-only` text rather than an `aria-label`, so the name starts with what is visible; a polite live region says when it changes.
- Opening a product moves focus to it. The large photo is a button named by its alt text that opens the viewer and returns focus to it; each thumbnail is named for its view ("Show from above") and pressed when shown.
- Glaze and size are toggle groups named by their labels; arrow keys move between choices.
- The cart drawer takes focus and returns it to the cart button. The free-delivery track reads as "€62.00 of €80.00 for free delivery". Each line's quantity field and remove button are named for the line ("Quantity of Tea cup", "Remove Tea cup, Celadon").
- Checkout: each part is a fieldset with a legend; delivery or pickup is a radio group whose rows read their cost. Errors are text under each field; the first one takes focus. The confirmation takes focus.
