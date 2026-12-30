import * as T from "three";
import { buildNeighborhood } from "../neighborhood.js";

export function buildSettlements(scene, world, field, textures) {
  return buildNeighborhood(T, scene, world, field, textures);
}
