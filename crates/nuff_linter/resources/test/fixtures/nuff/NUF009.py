async def tangled(session: object, rows: list[int], paid: bool) -> int:
    if not rows:
        return 0
    elif paid:
        await session.commit()
    total = sum(row for row in rows if row > 0)
    return total if total else -1


async def three_decisions(session: object, rows: list[int]) -> int:
    if not rows:
        return 0
    while rows:
        rows.pop()
    await session.commit()
    return 1 if rows else 2


def pure(rows: list[int], kind: str) -> int:
    if not rows:
        return 0
    elif kind == "a":
        return 1
    match kind:
        case "b":
            return 2
        case "c":
            return 3
    return 4


async def matches(session: object, kind: str) -> int:
    match kind:
        case "a":
            return 1
        case "b":
            return 2
        case "c":
            return 3
        case _:
            await session.commit()
            return 4
