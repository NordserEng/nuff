from sqlalchemy import select


async def charges(session: object, company_id: int) -> list[object]:
    return list((await session.execute(select(object))).scalars())
