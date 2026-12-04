import { Head, Link } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <>
            <Head title={`${error.status}`} />
            <main className="bg-graph grid min-h-screen place-items-center px-6">
                <div className="max-w-md">
                    <p className="text-7xl font-extrabold tracking-tight text-signal">{error.status}</p>
                    <h1 className="mt-4 text-2xl font-bold tracking-tight">{error.message}</h1>
                    <Link href="/dashboard" className="mt-6 inline-block font-semibold text-signal hover:underline">
                        Back to your overview
                    </Link>
                </div>
            </main>
        </>
    );
}
