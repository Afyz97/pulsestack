import { Head, Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Logo } from '@/components/Logo';

interface Props {
    title: string;
    heading: string;
    children: ReactNode;
}

/** A trace that idles along, spikes once, and recovers: what the product watches for. */
const TRACE =
    'M0 120 L60 118 L90 121 L120 116 L150 120 L180 117 L210 119 L240 112 L255 40 L268 168 L282 106 L300 121 L330 118 L360 120 L390 116 L420 119 L450 117 L480 120';

export default function AuthLayout({ title, heading, children }: Props) {
    return (
        <>
            <Head title={title} />
            <div className="grid min-h-screen lg:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)]">
                <main className="flex flex-col justify-center px-6 py-12 sm:px-12">
                    <div className="mx-auto w-full max-w-sm">
                        <Link
                            href="/login"
                            className="mb-12 inline-flex items-center gap-2.5 text-lg font-bold tracking-tight"
                        >
                            <Logo className="size-7" />
                            PulseStack
                        </Link>
                        <h1 className="text-3xl font-bold tracking-tight text-balance">{heading}</h1>
                        <div className="mt-8">{children}</div>
                    </div>
                </main>

                <aside
                    aria-hidden="true"
                    className="relative hidden overflow-hidden border-l border-line bg-sunken lg:block"
                >
                    <div className="absolute inset-0 bg-graph" />
                    <div className="relative flex h-full flex-col justify-center px-14">
                        <svg viewBox="0 0 480 200" className="w-full max-w-xl overflow-visible">
                            <path
                                d={TRACE}
                                pathLength={1}
                                fill="none"
                                strokeWidth={2.5}
                                strokeLinejoin="round"
                                className="animate-trace stroke-signal"
                            />
                            <circle cx="255" cy="40" r="5" className="fill-down" />
                        </svg>
                        <p className="mt-10 max-w-md text-2xl leading-snug font-semibold tracking-tight text-balance">
                            Know your endpoints are slowing down before the people who use them do.
                        </p>
                    </div>
                </aside>
            </div>
        </>
    );
}
