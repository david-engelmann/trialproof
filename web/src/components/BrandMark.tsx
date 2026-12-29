export function BrandMark({ size = 30 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 40 40"
      fill="none"
      aria-hidden="true"
    >
      <rect width="40" height="40" rx="10" fill="#0f1524" stroke="rgba(148,163,184,0.22)" strokeWidth="1" />
      <path
        d="M20 6L32 23H8L20 6Z"
        fill="#1d4ed8"
        fillOpacity="0.28"
        stroke="#38bdf8"
        strokeWidth="1.9"
        strokeLinejoin="round"
      />
      <path
        d="M20 6V23"
        stroke="#38bdf8"
        strokeWidth="1.2"
        strokeDasharray="2.5 2"
      />
      <path
        d="M7 27H33L28.5 30.5H31.5V34.5H8.5V30.5H11.5L7 27Z"
        fill="#e2e8f0"
      />
      <path d="M10 27H30L27 29.2H13L10 27Z" fill="#34d399" />
    </svg>
  );
}
