// Props shared on every page by src/http/middleware/handle_inertia_requests.rs.
declare module '@inertiajs/core' {
    export interface InertiaConfig {
        sharedPageProps: {
            name: string;
            status: string | null;
            auth: { user: { name: string } | null };
        };
    }
}

export {};
