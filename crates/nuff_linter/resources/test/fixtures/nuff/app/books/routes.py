from datetime import date

from fastapi import APIRouter, Depends, Query

router = APIRouter()


@router.get("/archive/files")
async def archive_files(query: str | None = None, limit: int = Query(100), session: object = Depends(object)) -> date:
    return date.today()


def helper(disposition: str = "attachment") -> str:
    return disposition
