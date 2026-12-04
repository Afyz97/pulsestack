import { Form, Link, router } from '@inertiajs/react';
import { useState } from 'react';

import { buttonClass } from '@/components/Field';
import { MonitorFields, monitorPayload } from '@/components/MonitorFields';
import AppLayout from '@/layouts/AppLayout';
import type { Monitor, Project } from '@/types';

export default function Edit({ monitor, project }: { monitor: Monitor; project: Project }) {
    const [confirming, setConfirming] = useState(false);

    return (
        <AppLayout title={`Edit ${monitor.name}`}>
            <div className="mx-auto max-w-2xl">
                <nav aria-label="Breadcrumb" className="flex gap-2 text-sm text-muted">
                    <Link href={`/projects/${project.id}`} className="hover:text-ink hover:underline">
                        {project.name}
                    </Link>
                    <span aria-hidden="true">/</span>
                    <Link href={`/monitors/${monitor.id}`} className="hover:text-ink hover:underline">
                        {monitor.name}
                    </Link>
                </nav>
                <h1 className="mt-2 text-3xl font-extrabold tracking-tight">Edit monitor</h1>

                <Form
                    action={`/monitors/${monitor.id}`}
                    method="put"
                    transform={monitorPayload}
                    className="mt-8 grid gap-8"
                >
                    {({ errors, processing }) => (
                        <>
                            <MonitorFields monitor={monitor} errors={errors} />
                            <div className="flex flex-wrap gap-2">
                                <button type="submit" disabled={processing} className={buttonClass()}>
                                    Save monitor
                                </button>
                                <Link href={`/monitors/${monitor.id}`} className={buttonClass('quiet')}>
                                    Cancel
                                </Link>
                                <button
                                    type="button"
                                    onClick={() =>
                                        confirming ? router.delete(`/monitors/${monitor.id}`) : setConfirming(true)
                                    }
                                    onBlur={() => setConfirming(false)}
                                    className={`${buttonClass('danger')} ml-auto`}
                                >
                                    {confirming ? 'Delete monitor and its history' : 'Delete monitor'}
                                </button>
                            </div>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
