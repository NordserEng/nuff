from fastapi import APIRouter, Depends
from sqlalchemy import select, text

from app.billing.models import Charge

router = APIRouter()


@router.get("/charges")
async def charges(session: object = Depends(object)) -> list[object]:
    return list((await session.execute(select(Charge))).scalars())


@router.post("/charges")
async def charge(session: object = Depends(object)) -> None:
    session.add(Charge())
    await session.commit()


@router.get("/health")
async def health(session: object = Depends(object)) -> None:
    await session.execute(text("select 1"))


@router.get("/billing")
async def billing(session: object = Depends(object)) -> None:
    await bill(session)


async def bill(session: object) -> None: ...
