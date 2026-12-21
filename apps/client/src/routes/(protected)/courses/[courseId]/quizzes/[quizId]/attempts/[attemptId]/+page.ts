import { quizzesService } from "#lib/quizzes/service.ts"
import type { PageLoad } from "./$types"

export const load: PageLoad = async ({ params }) => {
	const quiz = await quizzesService.findOne(params.quizId)
	return {
		courseId: params.courseId,
		quizId: params.quizId,
		attemptId: params.attemptId,
		quizName: quiz.title,
	}
}
