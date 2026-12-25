#include <arpa/inet.h>
#include <errno.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

static void record(unsigned requested, unsigned actual, int result) {
    const char *path = "<Prüfordner>/evidence/binds.log";
    if (path == NULL) return;
    int fd = open(path, O_WRONLY | O_APPEND | O_CREAT, 0600);
    if (fd < 0) return;
    char line[128];
    int length = snprintf(line, sizeof(line), "%d requested=%u actual=%u result=%d\n",
                          getpid(), requested, actual, result);
    if (length > 0) (void)write(fd, line, (size_t)length);
    close(fd);
}

static int range_bind(int sock, const struct sockaddr *address, socklen_t length) {
    if (address == NULL || !(address->sa_family == AF_INET || address->sa_family == AF_INET6))
        return bind(sock, address, length);

    struct sockaddr_storage assigned = {0};
    socklen_t needed = address->sa_family == AF_INET ? sizeof(struct sockaddr_in) : sizeof(struct sockaddr_in6);
    if (length < needed || length > sizeof(assigned)) {
        errno = EINVAL;
        return -1;
    }
    memcpy(&assigned, address, length);
    in_port_t *port = address->sa_family == AF_INET
        ? &((struct sockaddr_in *)&assigned)->sin_port
        : &((struct sockaddr_in6 *)&assigned)->sin6_port;
    if (address->sa_family == AF_INET ? (ntohl(((struct sockaddr_in*)address)->sin_addr.s_addr) >> 24) != 127 : !IN6_IS_ADDR_LOOPBACK(&((struct sockaddr_in6*)address)->sin6_addr)) { errno = EACCES; return -1; }
    unsigned requested = ntohs(*port);
    unsigned first = 27960, last = 27979;
    if (requested && (requested < first || requested > last)) {
        record(requested, 0, EACCES);
        errno = EACCES;
        return -1;
    }
    int type = 0;
    socklen_t size = sizeof(type);
    if (getsockopt(sock, SOL_SOCKET, SO_TYPE, &type, &size) == 0 && type == SOCK_STREAM) {
        int enabled = 1;
        setsockopt(sock, SOL_SOCKET, SO_REUSEADDR, &enabled, sizeof(enabled));
    }
    int failure = EADDRINUSE;
    for (unsigned candidate = requested ? requested : first;
         candidate <= (requested ? requested : last); candidate++) {
        *port = htons(candidate);
        if (bind(sock, (const struct sockaddr *)&assigned, length) == 0) {
            struct sockaddr_storage got; socklen_t len=sizeof(got); if(getsockname(sock,(struct sockaddr *)&got,&len)) abort(); unsigned actual=ntohs(((struct sockaddr_in *)&got)->sin_port); if(actual!=candidate) abort(); record(requested, actual, 0);
            return 0;
        }
        failure = errno;
        if (failure != EADDRINUSE) break;
    }
    record(requested, 0, failure);
    errno = failure;
    return -1;
}

__attribute__((used, section("__DATA,__interpose")))
static const struct { const void *replacement; const void *original; } interpose = {
    (const void *)range_bind, (const void *)bind
};
#include <sys/uio.h>
static void observe(int fd,const void *buf,size_t len) {
 if (len<12 || memcmp(buf,"HTTP/1.",7)) return;
 char cwd[4096]; if(!getcwd(cwd,sizeof cwd)||(!strstr(cwd,"mixed-") && !strstr(cwd,"instanced-") && !strstr(cwd,"instanced-vtable") && !strstr(cwd,"instanced-dyn") && !strstr(cwd,"deep38-"))) return;
 char path[4096]; snprintf(path,sizeof path,"%s/evidence/http-%d",getenv("TMPDIR"),getpid());
 if(strstr(cwd,"deep38-") && len>=12 && !memcmp((const char*)buf+9,"501",3)) {
  char profiles[4096]; snprintf(profiles,sizeof profiles,"%s/evidence/501-%d",getenv("TMPDIR"),getpid());
  int dst=open(profiles,O_WRONLY|O_APPEND|O_CREAT,0600);
  if(dst>=0) {
   dprintf(dst,"Projekt %s\n",cwd);
   const char *files[]={"Cargo.toml",".cargo/config.toml"};
   for(size_t i=0;i<2;i++){int src=open(files[i],O_RDONLY); if(src<0)continue; char data[4096]; ssize_t n;dprintf(dst,"%s\n",files[i]); while((n=read(src,data,sizeof data))>0)write(dst,data,n);close(src);}
   close(dst);
  }
 }
 int out=open(path,O_WRONLY|O_APPEND|O_CREAT,0600); if(out<0)return;
 dprintf(out,"%s %d\n",cwd,getpid()); write(out,buf,len); close(out);
}
static ssize_t observed_write(int fd,const void *b,size_t n){observe(fd,b,n);return write(fd,b,n);}
static ssize_t observed_send(int fd,const void *b,size_t n,int flags){observe(fd,b,n);return send(fd,b,n,flags);}
__attribute__((used,section("__DATA,__interpose"))) static const struct {const void *r,*o;} obs[]={{observed_write,write},{observed_send,send}};
