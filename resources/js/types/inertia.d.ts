// Props shared on every page by src/http/middleware/handle_inertia_requests.rs.
declare module '@inertiajs/core' {
  export interface InertiaConfig {
    sharedPageProps: {
      name: string;
      registration_enabled: boolean;
      auth: { user: { email: string } | null };
    };
    flashDataType: {
      toast?: string;
    };
  }
}

export {};
