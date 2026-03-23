import { Accordion, Button, Group, Select } from "@mantine/core";
import { IconFilter2 } from "@tabler/icons-react";
import React from "react";

/**
 * Filer to filter profiles
 * @param gender gender options to select
 * @param categories categories to select from
 * @param onClick functio when filter is applied
 * @param onReset function to reset filter
 */
const FilterProfiles = (
  props: {
    gender: string[],
    categories: string[],
    onClick: (gender: string | null, category: string | null) => void,
    onReset: () => void
  }
) => {
  const [gender, selectGender] = React.useState<string | null>(null);
  const [category, selectCategort] = React.useState<string | null>(null);

  const reset = () => {
    selectGender(null);
    selectCategort(null);
    props.onReset();
  }

  return (
    <Accordion variant="separated">
      <Accordion.Item value="Filter">
        <Accordion.Control icon={<IconFilter2 aria-label="Open filter" />}>Filter</Accordion.Control>
        <Accordion.Panel>
          <Group align="flex-end">
            <Group justify="flex-start" align="flex-end">
              <Select
                label="Category"
                data={props.categories}
                value={category}
                allowDeselect={false}
                onChange={selectCategort}
              />
              <Select
                label="Gender"
                data={props.gender}
                allowDeselect={false}
                value={gender}
                onChange={selectGender}
              />
            </Group>
            <Group justify="space-between">
              <Button variant="outline" onClick={() => {
                if (gender || category) {
                  props.onClick(gender, category)
                }
              }}>Apply</Button>

              <Button color={"gray"} variant="subtle" onClick={reset}
                disabled={!gender && !category}>Reset</Button>
            </Group>
          </Group>

        </Accordion.Panel>
      </Accordion.Item>
    </Accordion>
  )
}

export { FilterProfiles };