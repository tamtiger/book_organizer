import { S } from "../../strings";
import type { TopicDto } from "../../types";

export const childrenOf = (topics: TopicDto[], id: number) => topics.filter((t) => t.parentId === id);
export const isFictionGroup = (topics: TopicDto[], t: TopicDto) => t.name === S.organize.fictionGroup && childrenOf(topics, t.id).length > 0;

/** The `<option>`s of a topic picker; a parent with children becomes a group. */
export function topicOptions(topics: TopicDto[]) {
  return topics
    .filter((t) => t.parentId === null)
    .flatMap((t) => {
      const kids = childrenOf(topics, t.id);
      if (kids.length === 0) {
        return [
          <option key={t.id} value={t.id}>
            {t.name}
          </option>,
        ];
      }
      return [
        <optgroup key={t.id} label={t.name}>
          {isFictionGroup(topics, t) ? null : <option value={t.id}>{t.name}</option>}
          {kids.map((k) => (
            <option key={k.id} value={k.id}>
              {k.name}
            </option>
          ))}
        </optgroup>,
      ];
    });
}
