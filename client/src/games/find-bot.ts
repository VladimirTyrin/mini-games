import { equals } from "@bufbuild/protobuf";

import { type BotKind, BotKindSchema } from "@/proto/minigames/v2/game_pb";

/** The same bot among `kinds`; `undefined` when it is not one of them. */
export function findBot(kinds: readonly BotKind[], bot: BotKind): BotKind | undefined {
  return kinds.find((kind) => equals(BotKindSchema, kind, bot));
}
