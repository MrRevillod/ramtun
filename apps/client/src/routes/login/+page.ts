import { redirect } from "@sveltejs/kit"
import { authStore } from "#lib/auth/store.svelte.ts"
import { authService } from "#lib/auth/service.ts"

export const load = async () => {
	await authService.bootstrapSession()

	if (authStore.isAuthenticated()) {
		throw redirect(302, "/")
	}
}
