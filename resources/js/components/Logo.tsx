export function Logo({ className = 'size-6' }: { className?: string }) {
    return (
        <svg viewBox="0 0 24 24" className={className} aria-hidden="true">
            <rect width="24" height="24" rx="7" className="fill-signal" />
            <path
                d="M3.5 13h4l2-5.5 3.5 10 2.5-6.5 1.5 2h3.5"
                fill="none"
                className="stroke-on-signal"
                strokeWidth="1.9"
                strokeLinecap="round"
                strokeLinejoin="round"
            />
        </svg>
    );
}
