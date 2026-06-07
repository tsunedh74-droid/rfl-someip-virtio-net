/* SOME/IP flood test — measures kernel fast-path throughput vs user-space */
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <netinet/in.h>
#include <time.h>

#define SOMEIP_PORT 30490
#define PKT_COUNT   100000

/* Minimal SOME/IP header — Request message */
static const uint8_t someip_hdr[16] = {
    0xFF, 0xFF,             /* Service ID: 0xFFFF (Magic Cookie) */
    0x00, 0x00,             /* Method ID */
    0x00, 0x00, 0x00, 0x08, /* Length: 8 */
    0x00, 0x01,             /* Client/Session ID */
    0x00, 0x02,
    0x01,                   /* Protocol version: 1 */
    0x01,                   /* Interface version */
    0x00,                   /* Msg type: REQUEST */
    0x00,                   /* Return code: OK */
};

int main(void) {
    int sock = socket(AF_INET, SOCK_DGRAM, 0);
    struct sockaddr_in dst = {
        .sin_family = AF_INET, .sin_port = htons(SOMEIP_PORT),
        .sin_addr.s_addr = inet_addr("192.168.100.2")
    };
    struct timespec t0, t1;
    clock_gettime(CLOCK_MONOTONIC, &t0);
    for (int i = 0; i < PKT_COUNT; i++)
        sendto(sock, someip_hdr, sizeof(someip_hdr), 0,
               (struct sockaddr*)&dst, sizeof(dst));
    clock_gettime(CLOCK_MONOTONIC, &t1);
    double dt = (t1.tv_sec - t0.tv_sec) + (t1.tv_nsec - t0.tv_nsec) * 1e-9;
    printf("Sent %d pkts in %.3fs = %.0f pkt/s\n", PKT_COUNT, dt, PKT_COUNT/dt);
    return 0;
}
