interface Props {
  svg: string;
  size?: number;
  className?: string;
}

function themize(svg: string): string {
  let out = svg
    .replace(/\bfill="(?!none\b)[^"]*"/g, 'fill="currentColor"')
    .replace(/\bstroke="(?!none\b)[^"]*"/g, 'stroke="currentColor"')
    .replace(/\s(width|height)="[^"]*"/g, "");
  out = out.replace(/<svg(\s|>)/, '<svg fill="currentColor" width="100%" height="100%"$1');
  return out;
}

export function SvgIcon({ svg, size = 24, className = "" }: Props) {
  return (
    <span
      aria-hidden
      className={`inline-block shrink-0 ${className}`}
      style={{ width: size, height: size, lineHeight: 0 }}
      dangerouslySetInnerHTML={{ __html: themize(svg) }}
    />
  );
}
