import time
from datetime import UTC, date, datetime

from app.platform.config import get_settings
from app.platform.time import utc_now


def reads_the_date() -> date:
    return date.today()


def reads_the_time() -> datetime:
    return datetime.now(UTC)


def reads_the_utc_clock() -> datetime:
    return utc_now()


def reads_the_settings() -> bool:
    return get_settings().billing_enabled


def reads_the_epoch() -> float:
    return time.time()


def builds_a_date() -> date:
    return date(2026, 12, 31)


def takes_the_date(today: date) -> date:
    return today
