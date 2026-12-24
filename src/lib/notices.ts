// Los avisos ya escritos que puede mandar un musico (spec 101).

import type { Problem } from "./types";

export const PROBLEMS: Record<Problem, string> = {
  cant_hear: "No me oigo",
  feedback: "Hay un pitido",
  too_loud: "Está muy alto",
  help: "Necesito ayuda",
};

export const PROBLEM_IDS = Object.keys(PROBLEMS) as Problem[];
