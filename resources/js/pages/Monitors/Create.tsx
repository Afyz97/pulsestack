import { Form, Link } from '@inertiajs/react';

import { buttonClass } from '@/components/Field';
import { MonitorFields, monitorPayload } from '@/components/MonitorFields';
import AppLayout from '@/layouts/AppLayout';
import type { Project } from '@/types';

export default function Create({ project }: { project: Project }) {
    return (
        <AppLayout title="Add monitor">
            <div className="mx-auto max-w-2xl">
                <nav aria-label="Breadcrumb" className="text-sm text-muted">
                    <Link href={`/projects/${project.id}`} className="hover:text-ink hover:underline">
                        {project.name}
                    </Link>
                </nav>
                <h1 className="mt-2 text-3xl font-extrabold tracking-tight">Add a monitor</h1>
                <p className="mt-2 text-muted">The first check runs within seconds of saving.</p>

                <Form
                    action={`/projects/${project.id}/monitors`}
                    method="post"
                    transform={monitorPayload}
                    className="mt-8 grid gap-8"
                >
                    {({ errors, processing }) => (
                        <>
                            <MonitorFields errors={errors} />
                            <div className="flex gap-2">
                                <button type="submit" disabled={processing} className={buttonClass()}>
                                    {processing ? 'Adding monitor…' : 'Add monitor'}
                                </button>
                                <Link href={`/projects/${project.id}`} className={buttonClass('quiet')}>
                                    Cancel
                                </Link>
                            </div>
                        </>
                    )}
                </Form>
            </div>
        </AppLayout>
    );
}
