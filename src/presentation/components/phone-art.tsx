interface PhoneArtProps {
  accent?: string;
  compact?: boolean;
}

export function PhoneArt({ accent = "#ff5c35", compact = false }: PhoneArtProps) {
  return (
    <div className={`phone-art ${compact ? "phone-art--compact" : ""}`} aria-hidden="true">
      <div className="phone-art__shadow" />
      <div className="phone-art__body" style={{ background: accent }}>
        <div className="phone-art__camera phone-art__camera--one" />
        <div className="phone-art__camera phone-art__camera--two" />
        <div className="phone-art__camera phone-art__camera--three" />
        <div className="phone-art__flash" />
        <span className="phone-art__mark">P</span>
      </div>
    </div>
  );
}
