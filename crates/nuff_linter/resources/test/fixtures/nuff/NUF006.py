from datetime import date

from fastapi import Depends


def without_defaults(session: object, company_id: int) -> None: ...


def positional_default(session: object, lock: bool = True) -> None: ...


def none_default(company_id: int, today: date | None = None) -> None: ...


def keyword_only_default(session: object, *, description: str | None = None, period: str = "") -> None: ...


async def async_default(session: object, limit: int = 100) -> None: ...


def dependency_below_the_route(session: object = Depends(object)) -> None: ...


class Register:
    def method_default(self, year: int = 2026) -> None: ...


sorter = lambda items, reverse=False: sorted(items, reverse=reverse)
