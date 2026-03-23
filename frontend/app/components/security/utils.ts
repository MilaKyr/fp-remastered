/**
 * Groups the array into subgroups
 * @param array array to group
 * @param size size of the group
 * @returns 
 */
export function chunk<T>(array: T[], size: number): T[][] {
    if (!array.length) {
        return [];
    }
    const head = array.slice(0, size);
    const tail = array.slice(size);
    return [head, ...chunk(tail, size)];
}
